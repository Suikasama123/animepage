use std::sync::LazyLock;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::http::HeaderMap;
use chrono::{DateTime, NaiveDateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tower_sessions::Session;

use crate::{
    crypto::token_urlsafe,
    error::{AppError, AppResult},
    models::Usuario,
    state::AppState,
};

// ---------------------------------------------------------------------------
// Contraseñas (Argon2id)
// ---------------------------------------------------------------------------

static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(b"hash-de-relleno-no-utilizable", &salt)
        .expect("Argon2 disponible")
        .to_string()
});

pub async fn hash_password(password: &str) -> AppResult<String> {
    let password = password.to_string();
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::Internal(format!("Argon2: {e}")))
    })
    .await
    .map_err(AppError::interno)?
}

pub async fn verificar_password(password: &str, hash: &str) -> bool {
    let password = password.to_string();
    let hash = hash.to_string();
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .unwrap_or(false)
}

pub async fn verificar_password_relleno(password: &str) {
    let _ = verificar_password(password, &DUMMY_HASH).await;
}

const PASSWORDS_COMUNES: &[&str] = &[
    "123456789012",
    "password1234",
    "contrasena123",
    "qwertyuiop12",
    "administrador1",
    "administrador123",
    "seguridad2026",
    "seguridad2026",
    "password123!",
    "admin12345678",
    "letmein123456",
    "welcome123456",
    "iloveyou1234",
    "monkey123456",
    "dragon123456",
    "football1234",
    "abc123456789",
    "1234567890ab",
    "qwerty123456",
    "contraseña123",
    "aniverse123456",
    "animestore123",
    "otaku12345678",
];

pub fn validar_password(password: &str, email: &str, nombre: &str) -> Vec<String> {
    let mut errores = Vec::new();
    if password.chars().count() < 12 {
        errores.push("La contraseña debe tener al menos 12 caracteres.".to_string());
    }
    if password.len() > 128 {
        errores.push("La contraseña no puede superar los 128 bytes.".to_string());
    }
    if password.trim() != password {
        errores.push("La contraseña no debe comenzar ni terminar con espacios.".to_string());
    }

    let clases = [
        password.chars().any(|c| c.is_ascii_lowercase()),
        password.chars().any(|c| c.is_ascii_uppercase()),
        password.chars().any(|c| c.is_ascii_digit()),
        password.chars().any(|c| !c.is_alphanumeric()),
    ]
    .into_iter()
    .filter(|v| *v)
    .count();
    if clases < 3 {
        errores.push(
            "Use al menos tres tipos: minúsculas, mayúsculas, dígitos y símbolos.".to_string(),
        );
    }

    if PASSWORDS_COMUNES.contains(&password.to_ascii_lowercase().as_str()) {
        errores.push("La contraseña aparece en la lista de contraseñas frecuentes.".to_string());
    }

    let minuscula = password.to_lowercase();
    if let Some((local, _)) = email.split_once('@') {
        if local.len() >= 4 && minuscula.contains(&local.to_lowercase()) {
            errores.push("La contraseña no debe contener la parte local del correo.".to_string());
        }
    }
    for parte in nombre.split([' ', '.', '_', '-']) {
        if parte.chars().count() >= 4 && minuscula.contains(&parte.to_lowercase()) {
            errores.push("La contraseña no debe contener su nombre.".to_string());
            break;
        }
    }

    let mut repetidos = 1;
    let mut anterior = None;
    for c in password.chars() {
        if Some(c) == anterior {
            repetidos += 1;
            if repetidos >= 4 {
                errores.push("Evite repetir el mismo carácter cuatro veces seguidas.".to_string());
                break;
            }
        } else {
            repetidos = 1;
            anterior = Some(c);
        }
    }

    errores
}

// ---------------------------------------------------------------------------
// Validación de entrada
// ---------------------------------------------------------------------------

static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+$")
        .expect("regex de correo")
});
static NOMBRE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L} '.\-]{2,80}$").expect("regex de nombre"));
static TELEFONO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\+?[0-9][0-9 ()\-]{5,19}$").expect("regex de teléfono"));

pub fn normalizar_email(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn email_valido(email: &str) -> bool {
    email.len() <= 254 && EMAIL_RE.is_match(email)
}

pub fn nombre_valido(nombre: &str) -> bool {
    NOMBRE_RE.is_match(nombre.trim())
}

pub fn telefono_valido(telefono: &str) -> bool {
    let telefono = telefono.trim();
    let digitos = telefono.chars().filter(|c| c.is_ascii_digit()).count();
    TELEFONO_RE.is_match(telefono) && (7..=15).contains(&digitos)
}

pub fn limpiar_texto(texto: &str, maximo: usize, permitir_saltos: bool) -> String {
    let mut salida: String = texto
        .trim()
        .chars()
        .filter(|c| {
            c.is_ascii_graphic() || *c == ' ' || (permitir_saltos && (*c == '\n' || *c == '\t'))
        })
        .collect();
    if salida.chars().count() > maximo {
        salida = salida.chars().take(maximo).collect();
    }
    salida
}

pub fn entero_rango(valor: &str, minimo: i64, maximo: i64) -> Option<i64> {
    let numero = valor.trim().parse::<i64>().ok()?;
    (minimo..=maximo).contains(&numero).then_some(numero)
}

pub fn seguro_redirect(destino: Option<&str>, defecto: &str) -> String {
    let Some(destino) = destino else {
        return defecto.to_string();
    };
    if !destino.starts_with('/') || destino.starts_with("//") || destino.contains('\\') {
        return defecto.to_string();
    }
    if destino.contains("://") {
        return defecto.to_string();
    }
    destino.to_string()
}

pub fn enmascarar_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, dominio)) => {
            let visible: String = local.chars().take(2).collect();
            format!("{visible}***@{dominio}")
        }
        None => "***".to_string(),
    }
}

// ---------------------------------------------------------------------------
// CSRF y mensajes flash
// ---------------------------------------------------------------------------

pub async fn csrf(session: &Session) -> AppResult<String> {
    if let Some(token) = session
        .get::<String>("csrf")
        .await
        .map_err(AppError::interno)?
    {
        return Ok(token);
    }
    let token = token_urlsafe(32)?;
    session
        .insert("csrf", &token)
        .await
        .map_err(AppError::interno)?;
    Ok(token)
}

pub async fn validar_csrf(
    state: &AppState,
    session: &Session,
    headers: &HeaderMap,
    recibido: &str,
) -> AppResult<()> {
    let esperado = session
        .get::<String>("csrf")
        .await
        .map_err(AppError::interno)?
        .unwrap_or_default();
    let valido = !esperado.is_empty()
        && !recibido.is_empty()
        && esperado.as_bytes().ct_eq(recibido.as_bytes()).into();

    // Defensa adicional: si el navegador envía Origin, debe coincidir.
    let origen_ok = match headers.get("origin").and_then(|v| v.to_str().ok()) {
        None => true,
        Some(origen) => {
            let host = headers
                .get("host")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            origen
                .split("://")
                .nth(1)
                .map(|netloc| netloc.eq_ignore_ascii_case(host))
                .unwrap_or(false)
        }
    };

    if !valido || !origen_ok {
        auditar(
            state,
            None,
            None,
            "csrf_rechazado",
            "denegado",
            None,
            None,
            "Token CSRF ausente, inválido u origen distinto",
            headers,
        )
        .await;
        return Err(AppError::BadRequest(
            "La solicitud no pudo validarse. Recargue la página e intente nuevamente.".into(),
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mensaje {
    pub tipo: String,
    pub texto: String,
}

pub async fn flash(session: &Session, tipo: &str, texto: impl Into<String>) -> AppResult<()> {
    let mut mensajes = session
        .get::<Vec<Mensaje>>("flash")
        .await
        .map_err(AppError::interno)?
        .unwrap_or_default();
    mensajes.push(Mensaje {
        tipo: tipo.to_string(),
        texto: texto.into(),
    });
    if mensajes.len() > 10 {
        mensajes.drain(0..mensajes.len() - 10);
    }
    session
        .insert("flash", &mensajes)
        .await
        .map_err(AppError::interno)?;
    Ok(())
}

pub async fn tomar_flash(session: &Session) -> Vec<Mensaje> {
    match session.remove::<Vec<Mensaje>>("flash").await {
        Ok(Some(mensajes)) => mensajes,
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Usuario, sesión y RBAC
// ---------------------------------------------------------------------------

pub async fn buscar_usuario_id(pool: &sqlx::SqlitePool, id: i64) -> AppResult<Option<Usuario>> {
    let fila = sqlx::query(
        "SELECT id, email, nombre, password_hash, rol, activo, totp_secret_enc,
                totp_habilitado, totp_ultimo_paso, intentos_fallidos, bloqueado_hasta,
                session_version, creado_en
         FROM usuarios WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(fila.map(|fila| Usuario::desde_fila(&fila)))
}

pub async fn buscar_usuario_email(
    pool: &sqlx::SqlitePool,
    email: &str,
) -> AppResult<Option<Usuario>> {
    let fila = sqlx::query(
        "SELECT id, email, nombre, password_hash, rol, activo, totp_secret_enc,
                totp_habilitado, totp_ultimo_paso, intentos_fallidos, bloqueado_hasta,
                session_version, creado_en
         FROM usuarios WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    Ok(fila.map(|fila| Usuario::desde_fila(&fila)))
}

pub async fn usuario_actual(state: &AppState, session: &Session) -> AppResult<Option<Usuario>> {
    let Some(user_id) = session
        .get::<i64>("user_id")
        .await
        .map_err(AppError::interno)?
    else {
        return Ok(None);
    };

    let Some(usuario) = buscar_usuario_id(&state.pool, user_id).await? else {
        session.clear().await;
        return Ok(None);
    };

    let version_sesion = session
        .get::<i64>("session_version")
        .await
        .map_err(AppError::interno)?;
    if !usuario.activo || version_sesion != Some(usuario.session_version) {
        session.clear().await;
        return Ok(None);
    }

    let ahora = Utc::now().timestamp();
    let ultima = session
        .get::<i64>("last_seen")
        .await
        .map_err(AppError::interno)?;
    if let Some(ultima) = ultima {
        if ahora.saturating_sub(ultima) > state.config.session_minutes * 60 {
            session.clear().await;
            return Ok(None);
        }
    }
    session
        .insert("last_seen", ahora)
        .await
        .map_err(AppError::interno)?;

    Ok(Some(usuario))
}

pub async fn requerir_usuario(
    state: &AppState,
    session: &Session,
    next: &str,
) -> AppResult<Usuario> {
    usuario_actual(state, session)
        .await?
        .ok_or_else(|| AppError::NoAuth(next.to_string()))
}

pub async fn requerir_rol(
    state: &AppState,
    session: &Session,
    headers: &HeaderMap,
    roles: &[&str],
    next: &str,
) -> AppResult<Usuario> {
    let usuario = requerir_usuario(state, session, next).await?;
    if !roles.contains(&usuario.rol.as_str()) {
        auditar(
            state,
            Some(&usuario),
            None,
            "acceso_denegado",
            "denegado",
            Some("ruta"),
            Some(next),
            &format!("Rol {} intentó acceder a {}", usuario.rol, next),
            headers,
        )
        .await;
        return Err(AppError::Forbidden);
    }
    Ok(usuario)
}

pub fn es_staff(usuario: &Usuario) -> bool {
    matches!(usuario.rol.as_str(), "vendedor" | "administrador")
}

// ---------------------------------------------------------------------------
// Auditoría
// ---------------------------------------------------------------------------

pub fn ip_cliente(headers: &HeaderMap, confiar_proxy: bool) -> String {
    if confiar_proxy {
        if let Some(valor) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            if let Some(primera) = valor.split(',').next() {
                return primera.trim().chars().take(45).collect();
            }
        }
        if let Some(valor) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
            return valor.trim().chars().take(45).collect();
        }
    }
    "local".to_string()
}

#[allow(clippy::too_many_arguments)]
pub async fn auditar(
    state: &AppState,
    actor: Option<&Usuario>,
    actor_email: Option<&str>,
    accion: &str,
    resultado: &str,
    entidad: Option<&str>,
    entidad_id: Option<&str>,
    detalle: &str,
    headers: &HeaderMap,
) {
    let email = actor_email
        .map(|v| v.to_string())
        .or_else(|| actor.map(|u| u.email.clone()))
        .unwrap_or_else(|| "anonimo".to_string());
    let agente = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .chars()
        .take(200)
        .collect::<String>();
    let resultado = if matches!(resultado, "ok" | "fallo" | "denegado") {
        resultado
    } else {
        "ok"
    };

    let consulta = sqlx::query(
        "INSERT INTO auditoria
            (actor_id, actor_email, accion, resultado, entidad, entidad_id, ip, user_agent, detalle)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(actor.map(|u| u.id))
    .bind(email.chars().take(254).collect::<String>())
    .bind(accion.chars().take(80).collect::<String>())
    .bind(resultado)
    .bind(entidad.map(|v| v.chars().take(80).collect::<String>()))
    .bind(entidad_id.map(|v| v.chars().take(80).collect::<String>()))
    .bind(ip_cliente(headers, state.config.trust_proxy))
    .bind(agente)
    .bind(detalle.chars().take(500).collect::<String>());

    if let Err(error) = consulta.execute(&state.pool).await {
        tracing::error!("No se pudo registrar auditoría: {error}");
    }
}

// ---------------------------------------------------------------------------
// Fechas y formatos
// ---------------------------------------------------------------------------

pub fn ahora_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

pub fn parsear_iso(valor: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(valor)
        .map(|fecha| fecha.with_timezone(&Utc))
        .ok()
        .or_else(|| {
            NaiveDateTime::parse_from_str(valor.get(..19)?, "%Y-%m-%dT%H:%M:%S")
                .ok()
                .map(|fecha| fecha.and_utc())
        })
}

pub fn formato_precio(centavos: i64) -> String {
    let signo = if centavos < 0 { "-" } else { "" };
    let absoluto = centavos.abs();
    let enteros = absoluto / 100;
    let decimales = absoluto % 100;
    let mut texto = String::new();
    let digitos = enteros.to_string();
    for (indice, caracter) in digitos.chars().enumerate() {
        if indice > 0 && (digitos.len() - indice).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(caracter);
    }
    format!("{signo}${texto},{decimales:02}")
}

pub fn formato_fecha(valor: &str) -> String {
    if valor.len() < 19 {
        return valor.to_string();
    }
    match NaiveDateTime::parse_from_str(&valor[..19], "%Y-%m-%dT%H:%M:%S") {
        Ok(fecha) => fecha.format("%d/%m/%Y %H:%M").to_string(),
        Err(_) => valor[..19].replace('T', " "),
    }
}

pub fn estado_legible(estado: &str) -> &'static str {
    match estado {
        "pendiente" => "Pendiente",
        "pagado" => "Pagado",
        "enviado" => "Enviado",
        "entregado" => "Entregado",
        "cancelado" => "Cancelado",
        _ => "Desconocido",
    }
}

pub fn rol_legible(rol: &str) -> &'static str {
    match rol {
        "cliente" => "Cliente",
        "vendedor" => "Vendedor",
        "administrador" => "Administrador",
        "auditor" => "Auditor",
        _ => "Desconocido",
    }
}

pub fn celda_csv(valor: &str) -> String {
    if matches!(
        valor.chars().next(),
        Some('=' | '+' | '-' | '@' | '\t' | '\r')
    ) {
        format!("'{valor}")
    } else {
        valor.to_string()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formato_dinero() {
        assert_eq!(formato_precio(123456), "$1.234,56");
        assert_eq!(formato_precio(5), "$0,05");
    }

    #[test]
    fn valida_correo_y_telefono() {
        assert!(email_valido("cliente@aniverse.example"));
        assert!(!email_valido("sin-arroba"));
        assert!(telefono_valido("+1 555 0100"));
        assert!(!telefono_valido("123"));
    }

    #[test]
    fn politica_de_contrasenas() {
        assert!(!validar_password("corta", "a@b.example", "Ana").is_empty());
        assert!(validar_password("AniVerse-Segura-2026!", "ana@b.example", "Ana").is_empty());
    }

    #[test]
    fn redireccion_solo_interna() {
        assert_eq!(seguro_redirect(Some("https://evil.example"), "/"), "/");
        assert_eq!(seguro_redirect(Some("//evil.example"), "/"), "/");
        assert_eq!(seguro_redirect(Some("/carrito"), "/"), "/carrito");
    }
}
