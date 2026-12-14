use std::env;

use base64::{engine::general_purpose::STANDARD, Engine as _};

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub database_path: String,
    pub secret_key: Vec<u8>,
    pub data_key: [u8; 32],
    pub totp_key: [u8; 32],
    pub session_minutes: i64,
    pub cookie_secure: bool,
    pub force_https: bool,
    pub trust_proxy: bool,
    pub ratelimit_enabled: bool,
    pub use_tls: bool,
    pub ssl_cert: String,
    pub ssl_key: String,
}

fn bool_env(nombre: &str, defecto: bool) -> bool {
    match env::var(nombre) {
        Ok(v) => matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "si" | "sí" | "yes" | "on"
        ),
        Err(_) => defecto,
    }
}

fn clave_32(nombre: &str) -> Result<[u8; 32], String> {
    let valor = env::var(nombre).map_err(|_| {
        format!("Falta la variable {nombre}. Ejecute: cargo run --bin generar-secretos")
    })?;
    let crudo = STANDARD
        .decode(valor.trim())
        .map_err(|_| format!("{nombre} no es base64 válido"))?;
    if crudo.len() != 32 {
        return Err(format!("{nombre} debe ser base64 de exactamente 32 bytes"));
    }
    let mut clave = [0u8; 32];
    clave.copy_from_slice(&crudo);
    Ok(clave)
}

impl Config {
    pub fn desde_entorno() -> Result<Self, String> {
        let _ = dotenvy::dotenv();
        let secreto = env::var("SECRET_KEY").map_err(|_| {
            "Falta SECRET_KEY. Ejecute: cargo run --bin generar-secretos".to_string()
        })?;
        if secreto.len() < 50 {
            return Err("SECRET_KEY debe tener al menos 50 caracteres aleatorios".into());
        }

        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:5000".into()),
            database_path: env::var("DATABASE_PATH")
                .unwrap_or_else(|_| "instance/aniverse.db".into()),
            secret_key: secreto.into_bytes(),
            data_key: clave_32("DATA_ENC_KEY")?,
            totp_key: clave_32("TOTP_ENC_KEY")?,
            session_minutes: env::var("SESSION_MINUTOS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
            cookie_secure: bool_env("COOKIE_SECURE", false),
            force_https: bool_env("FORCE_HTTPS", false),
            trust_proxy: bool_env("TRUST_PROXY", false),
            ratelimit_enabled: bool_env("RATELIMIT_ENABLED", true),
            use_tls: bool_env("USE_TLS", false),
            ssl_cert: env::var("SSL_CERT").unwrap_or_else(|_| "certs/dev-cert.pem".into()),
            ssl_key: env::var("SSL_KEY").unwrap_or_else(|_| "certs/dev-key.pem".into()),
        })
    }
}
