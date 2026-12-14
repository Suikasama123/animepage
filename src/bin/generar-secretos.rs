//! Genera los valores secretos necesarios para ejecutar la aplicación.
//!
//! Uso: `cargo run --bin generar-secretos`
//!
//! Copie la salida a un archivo `.env` local (nunca lo versione).

use base64::{engine::general_purpose::STANDARD, Engine as _};

fn aleatorio(n: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; n];
    getrandom::getrandom(&mut bytes).expect("el sistema no tiene entropía disponible");
    bytes
}

fn main() {
    let secreto = STANDARD.encode(aleatorio(64));
    let datos = STANDARD.encode(aleatorio(32));
    let totp = STANDARD.encode(aleatorio(32));

    println!("# Pegue estas líneas en su archivo .env (no las comparta)");
    println!("SECRET_KEY={secreto}");
    println!("DATA_ENC_KEY={datos}");
    println!("TOTP_ENC_KEY={totp}");
    println!();
    println!("# Opcionales");
    println!("BIND_ADDR=127.0.0.1:5000");
    println!("DATABASE_PATH=instance/aniverse.db");
    println!("SESSION_MINUTOS=30");
    println!("COOKIE_SECURE=false");
    println!("FORCE_HTTPS=false");
    println!("TRUST_PROXY=false");
    println!("USE_TLS=false");
    println!("SSL_CERT=certs/dev-cert.pem");
    println!("SSL_KEY=certs/dev-key.pem");
}
