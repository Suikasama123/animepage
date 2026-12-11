use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use chrono::Utc;
use serde::Deserialize;
use tower_sessions::Session;

use crate::{
    crypto::{cifrar, descifrar},
    error::{AppError, AppResult},
    models::Usuario,
    security::{
        auditar, buscar_usuario_email, buscar_usuario_id, csrf, email_valido, flash, hash_password,
        limpiar_texto, nombre_valido, normalizar_email, requerir_usuario, seguro_redirect,
        usuario_actual, validar_csrf, validar_password, verificar_password,
        verificar_password_relleno,
    },
    state::AppState,
    templates::{base, combinar, render},
    totp,
};

const PENDING_MAX_SEGUNDOS: i64 = 300;

// ---------------------------------------------------------------------------
// Formularios
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct LoginQuery {
    pub next: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
    pub next: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct RegistroForm {
    pub nombre: String,
    pub email: String,
    pub password: String,
    pub password2: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct TotpForm {
    pub codigo: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct LogoutForm {
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CuentaForm {
    pub password_actual: String,
    pub password_nueva: String,
    pub password_confirmacion: String,
    pub csrf_token: String,
}

// ---------------------------------------------------------------------------
// Utilidades de sesión
// ---------------------------------------------------------------------------

async fn preparar_pendiente(session: &Session, user_id: i64, next: &str) -> AppResult<()> {
    session.clear().await;
    session.cycle_id().await.map_err(AppError::interno)?;
    session
        .insert("pending_user_id", user_id)
        .await
        .map_err(AppError::interno)?;
    session
        .insert("pending_since", Utc::now().timestamp())
        .await
        .map_err(AppError::interno)?;
    session
        .insert("pending_attempts", 0i64)
        .await
        .map_err(AppError::interno)?;
    session
        .insert("pending_next", next.to_string())
        .await
        .map_err(AppError::interno)?;
    csrf(session).await?;
    Ok(())
}

async fn limpiar_pendiente(session: &Session) {
    let _ = session.remove::<i64>("pending_user_id").await;
    let _ = session.remove::<i64>("pending_since").await;
    let _ = session.remove::<i64>("pending_attempts").await;
    let _ = session.remove::<String>("pending_next").await;
}

async fn pendiente_valido(session: &Session) -> Option<i64> {
    let user_id = session.get::<i64>("pending_user_id").await.ok().flatten()?;
    let desde = session
        .get::<i64>("pending_since")
        .await
        .ok()
        .flatten()
        .unwrap_or(0);
    if Utc::now().timestamp() - desde > PENDING_MAX_SEGUNDOS {
        limpiar_pendiente(session).await;
        return None;
    }
    Some(user_id)
}

async fn completar_login(session: &Session, usuario: &Usuario) -> AppResult<()> {
    session.clear().await;
    session.cycle_id().await.map_err(AppError::interno)?;
    session
        .insert("user_id", usuario.id)
        .await
        .map_err(AppError::interno)?;
    session
        .insert("session_version", usuario.session_version)
        .await
        .map_err(AppError::interno)?;
    session
        .insert("last_seen", Utc::now().timestamp())
        .await
        .map_err(AppError::interno)?;
    csrf(session).await?;
    Ok(())
}

async fn cuenta_bloqueada(usuario: &Usuario) -> bool {
    usuario
        .bloqueado_hasta
        .as_deref()
        .and_then(crate::security::parsear_iso)
        .is_some_and(|hasta| hasta > Utc::now())
}

async fn registrar_fallo_password(state: &AppState, usuario: &Usuario, headers: &HeaderMap) {
    let intentos = usuario.intentos_fallidos + 1;
    if intentos >= 5 {
        let hasta = (Utc::now() + chrono::Duration::minutes(15)).to_rfc3339();
        let _ = sqlx::query(
            "UPDATE usuarios SET intentos_fallidos = ?, bloqueado_hasta = ?, actualizado_en = ? WHERE id = ?",
        )
        .bind(intentos)
        .bind(&hasta)
        .bind(crate::security::ahora_iso())
        .bind(usuario.id)
        .execute(&state.pool)
        .await;
        auditar(
            state,
            None,
            Some(&usuario.email),
            "cuenta_bloqueada",
            "fallo",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            &format!("Bloqueo temporal tras {intentos} intentos fallidos"),
            headers,
        )
        .await;
    } else {
        let _ = sqlx::query(
            "UPDATE usuarios SET intentos_fallidos = ?, actualizado_en = ? WHERE id = ?",
        )
        .bind(intentos)
        .bind(crate::security::ahora_iso())
        .bind(usuario.id)
        .execute(&state.pool)
        .await;
    }
}

// ---------------------------------------------------------------------------
// Inicio de sesión
// ---------------------------------------------------------------------------

pub async fn login_get(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<LoginQuery>,
) -> AppResult<Response> {
    if usuario_actual(&state, &session).await?.is_some() {
        return Ok(Redirect::to("/").into_response());
    }
    let base = base(&state, &session, None).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "next": seguro_redirect(query.next.as_deref(), "/"),
        }),
    );
    Ok(render(&state, "auth/login.html", contexto)?.into_response())
}

pub async fn login_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;

    let ip = crate::security::ip_cliente(&headers, state.config.trust_proxy);
    if !state
        .limite
        .permitir(&format!("login:{ip}"), 20, Duration::from_secs(300))
    {
        auditar(
            &state,
            None,
            None,
            "login",
            "denegado",
            None,
            None,
            "Límite de intentos por IP",
            &headers,
        )
        .await;
        return Err(AppError::TooManyRequests);
    }

    let email = normalizar_email(&form.email);
    let destino = seguro_redirect(form.next.as_deref(), "/");

    if !email_valido(&email) || form.password.is_empty() {
        flash(&session, "error", "Credenciales inválidas.").await?;
        auditar(
            &state,
            None,
            Some(&email),
            "login",
            "fallo",
            Some("usuario"),
            None,
            "Formato de credenciales inválido",
            &headers,
        )
        .await;
        return render_login_error(&state, &session, &destino, StatusCode::UNAUTHORIZED).await;
    }

    let Some(usuario) = buscar_usuario_email(&state.pool, &email).await? else {
        verificar_password_relleno(&form.password).await;
        flash(&session, "error", "Credenciales inválidas.").await?;
        auditar(
            &state,
            None,
            Some(&email),
            "login",
            "fallo",
            Some("usuario"),
            None,
            "Usuario inexistente",
            &headers,
        )
        .await;
        return render_login_error(&state, &session, &destino, StatusCode::UNAUTHORIZED).await;
    };

    if cuenta_bloqueada(&usuario).await {
        flash(
            &session,
            "warning",
            "La cuenta está bloqueada temporalmente por intentos fallidos. Intente de nuevo más tarde.",
        )
        .await?;
        auditar(
            &state,
            None,
            Some(&email),
            "login",
            "denegado",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Intento sobre cuenta bloqueada",
            &headers,
        )
        .await;
        return render_login_error(&state, &session, &destino, StatusCode::LOCKED).await;
    }

    if !usuario.activo || !verificar_password(&form.password, &usuario.password_hash).await {
        registrar_fallo_password(&state, &usuario, &headers).await;
        flash(&session, "error", "Credenciales inválidas.").await?;
        auditar(
            &state,
            None,
            Some(&email),
            "login",
            "fallo",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Contraseña incorrecta o cuenta inactiva",
            &headers,
        )
        .await;
        return render_login_error(&state, &session, &destino, StatusCode::UNAUTHORIZED).await;
    }

    let _ = sqlx::query(
        "UPDATE usuarios SET intentos_fallidos = 0, bloqueado_hasta = NULL WHERE id = ?",
    )
    .bind(usuario.id)
    .execute(&state.pool)
    .await;

    preparar_pendiente(&session, usuario.id, &destino).await?;
    auditar(
        &state,
        None,
        Some(&email),
        "login",
        "ok",
        Some("usuario"),
        Some(&usuario.id.to_string()),
        "Contraseña correcta; pendiente segundo factor",
        &headers,
    )
    .await;

    if usuario.totp_habilitado {
        Ok(Redirect::to("/auth/totp").into_response())
    } else {
        flash(
            &session,
            "info",
            "Debe configurar su segundo factor antes de continuar.",
        )
        .await?;
        Ok(Redirect::to("/auth/totp/configurar").into_response())
    }
}

async fn render_login_error(
    state: &AppState,
    session: &Session,
    next: &str,
    codigo: StatusCode,
) -> AppResult<Response> {
    let base = base(state, session, None).await?;
    let contexto = combinar(base, serde_json::json!({ "next": next }));
    let html = render(state, "auth/login.html", contexto)?;
    Ok((codigo, html).into_response())
}

// ---------------------------------------------------------------------------
// TOTP
// ---------------------------------------------------------------------------

pub async fn totp_get(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let Some(user_id) = pendiente_valido(&session).await else {
        flash(
            &session,
            "warning",
            "El proceso de inicio de sesión expiró. Intente nuevamente.",
        )
        .await?;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    let Some(usuario) = buscar_usuario_id(&state.pool, user_id).await? else {
        limpiar_pendiente(&session).await;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    if !usuario.activo || !usuario.totp_habilitado {
        limpiar_pendiente(&session).await;
        return Ok(Redirect::to("/auth/login").into_response());
    }
    let base = base(&state, &session, None).await?;
    Ok(render(&state, "auth/totp.html", base)?.into_response())
}

pub async fn totp_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<TotpForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let Some(user_id) = pendiente_valido(&session).await else {
        flash(
            &session,
            "warning",
            "El proceso de inicio de sesión expiró. Intente nuevamente.",
        )
        .await?;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    let Some(usuario) = buscar_usuario_id(&state.pool, user_id).await? else {
        limpiar_pendiente(&session).await;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    if !usuario.activo || !usuario.totp_habilitado {
        limpiar_pendiente(&session).await;
        return Ok(Redirect::to("/auth/login").into_response());
    }

    let ip = crate::security::ip_cliente(&headers, state.config.trust_proxy);
    if !state.limite.permitir(
        &format!("totp:{user_id}:{ip}"),
        10,
        Duration::from_secs(300),
    ) {
        limpiar_pendiente(&session).await;
        auditar(
            &state,
            None,
            Some(&usuario.email),
            "totp",
            "denegado",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Límite de intentos TOTP",
            &headers,
        )
        .await;
        return Err(AppError::TooManyRequests);
    }

    let Some(secreto_cifrado) = usuario.totp_secret_enc.as_deref() else {
        limpiar_pendiente(&session).await;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    let secreto = match descifrar(secreto_cifrado, "totp_secret", &state.config.totp_key) {
        Ok(secreto) => secreto,
        Err(error) => {
            tracing::error!("Secreto TOTP ilegible para usuario {}: {error}", usuario.id);
            limpiar_pendiente(&session).await;
            flash(
                &session,
                "error",
                "No fue posible verificar el segundo factor. Contacte al administrador.",
            )
            .await?;
            return Ok(Redirect::to("/auth/login").into_response());
        }
    };

    let Some(paso) = totp::verificar(&secreto, form.codigo.trim(), usuario.totp_ultimo_paso) else {
        let intentos = session
            .get::<i64>("pending_attempts")
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
            + 1;
        let _ = session.insert("pending_attempts", intentos).await;
        auditar(
            &state,
            None,
            Some(&usuario.email),
            "totp",
            "fallo",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            &format!("Código TOTP inválido o reutilizado ({intentos})"),
            &headers,
        )
        .await;
        if intentos >= 5 {
            limpiar_pendiente(&session).await;
            flash(
                &session,
                "error",
                "Demasiados códigos incorrectos. Inicie sesión nuevamente.",
            )
            .await?;
            return Ok(Redirect::to("/auth/login").into_response());
        }
        flash(&session, "error", "Código de verificación incorrecto.").await?;
        let base = base(&state, &session, None).await?;
        let html = render(&state, "auth/totp.html", base)?;
        return Ok((StatusCode::UNAUTHORIZED, html).into_response());
    };

    let _ =
        sqlx::query("UPDATE usuarios SET totp_ultimo_paso = ?, actualizado_en = ? WHERE id = ?")
            .bind(paso)
            .bind(crate::security::ahora_iso())
            .bind(usuario.id)
            .execute(&state.pool)
            .await;

    let destino = seguro_redirect(
        session
            .get::<String>("pending_next")
            .await
            .ok()
            .flatten()
            .as_deref(),
        "/",
    );
    limpiar_pendiente(&session).await;
    let actualizado = buscar_usuario_id(&state.pool, usuario.id)
        .await?
        .ok_or(AppError::NotFound)?;
    completar_login(&session, &actualizado).await?;
    auditar(
        &state,
        Some(&actualizado),
        None,
        "login",
        "ok",
        Some("usuario"),
        Some(&actualizado.id.to_string()),
        "Inicio de sesión con contraseña y TOTP",
        &headers,
    )
    .await;
    flash(&session, "success", "Bienvenido de nuevo.").await?;
    Ok(Redirect::to(&destino).into_response())
}

// ---------------------------------------------------------------------------
// Configuración de TOTP
// ---------------------------------------------------------------------------

async fn usuario_para_totp(state: &AppState, session: &Session) -> AppResult<Option<Usuario>> {
    if let Some(usuario) = usuario_actual(state, session).await? {
        return Ok(Some(usuario));
    }
    if let Some(user_id) = pendiente_valido(session).await {
        return buscar_usuario_id(&state.pool, user_id).await;
    }
    Ok(None)
}

pub async fn configurar_totp_get(
    State(state): State<AppState>,
    session: Session,
) -> AppResult<Response> {
    let Some(usuario) = usuario_para_totp(&state, &session).await? else {
        flash(
            &session,
            "warning",
            "Debe iniciar sesión para configurar el segundo factor.",
        )
        .await?;
        return Ok(Redirect::to("/auth/login").into_response());
    };
    if usuario.totp_habilitado {
        flash(&session, "info", "El segundo factor ya está habilitado.").await?;
        let destino = if usuario_actual(&state, &session).await?.is_some() {
            "/"
        } else {
            "/auth/login"
        };
        return Ok(Redirect::to(destino).into_response());
    }

    if usuario.totp_secret_enc.is_none() {
        let secreto = totp::generar_secreto();
        let cifrado = cifrar(&secreto, "totp_secret", &state.config.totp_key)?;
        let _ =
            sqlx::query("UPDATE usuarios SET totp_secret_enc = ?, actualizado_en = ? WHERE id = ?")
                .bind(cifrado)
                .bind(crate::security::ahora_iso())
                .bind(usuario.id)
                .execute(&state.pool)
                .await;
    }

    let usuario = buscar_usuario_id(&state.pool, usuario.id)
        .await?
        .ok_or(AppError::NotFound)?;
    let secreto = descifrar(
        usuario.totp_secret_enc.as_deref().unwrap_or(""),
        "totp_secret",
        &state.config.totp_key,
    )?;
    let base = base(&state, &session, None).await?;
    let contexto = combinar(base, serde_json::json!({ "secreto": secreto }));
    Ok(render(&state, "auth/configurar_totp.html", contexto)?.into_response())
}

pub async fn configurar_totp_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<TotpForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let Some(usuario) = usuario_para_totp(&state, &session).await? else {
        return Ok(Redirect::to("/auth/login").into_response());
    };
    if usuario.totp_habilitado {
        return Ok(Redirect::to("/").into_response());
    }
    let secreto = descifrar(
        usuario.totp_secret_enc.as_deref().unwrap_or(""),
        "totp_secret",
        &state.config.totp_key,
    )?;

    let Some(paso) = totp::verificar(&secreto, form.codigo.trim(), None) else {
        auditar(
            &state,
            Some(&usuario),
            None,
            "totp_configuracion",
            "fallo",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Código de activación inválido",
            &headers,
        )
        .await;
        flash(
            &session,
            "error",
            "El código no es válido. Verifique la hora del dispositivo e intente otra vez.",
        )
        .await?;
        let base = base(&state, &session, None).await?;
        let contexto = combinar(base, serde_json::json!({ "secreto": secreto }));
        let html = render(&state, "auth/configurar_totp.html", contexto)?;
        return Ok((StatusCode::UNAUTHORIZED, html).into_response());
    };

    let _ = sqlx::query(
        "UPDATE usuarios SET totp_habilitado = 1, totp_ultimo_paso = ?,
            intentos_fallidos = 0, bloqueado_hasta = NULL, actualizado_en = ? WHERE id = ?",
    )
    .bind(paso)
    .bind(crate::security::ahora_iso())
    .bind(usuario.id)
    .execute(&state.pool)
    .await;
    auditar(
        &state,
        Some(&usuario),
        None,
        "totp_configuracion",
        "ok",
        Some("usuario"),
        Some(&usuario.id.to_string()),
        "Segundo factor TOTP activado",
        &headers,
    )
    .await;

    if usuario_actual(&state, &session).await?.is_some() {
        flash(
            &session,
            "success",
            "Segundo factor actualizado correctamente.",
        )
        .await?;
        return Ok(Redirect::to("/auth/cuenta").into_response());
    }

    let destino = seguro_redirect(
        session
            .get::<String>("pending_next")
            .await
            .ok()
            .flatten()
            .as_deref(),
        "/",
    );
    limpiar_pendiente(&session).await;
    let actualizado = buscar_usuario_id(&state.pool, usuario.id)
        .await?
        .ok_or(AppError::NotFound)?;
    completar_login(&session, &actualizado).await?;
    flash(
        &session,
        "success",
        "Segundo factor configurado. Bienvenido a Nakama Store.",
    )
    .await?;
    Ok(Redirect::to(&destino).into_response())
}

pub async fn totp_qr(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let Some(usuario) = usuario_para_totp(&state, &session).await? else {
        return Err(AppError::NotFound);
    };
    if usuario.totp_habilitado {
        return Err(AppError::NotFound);
    }
    let secreto = descifrar(
        usuario.totp_secret_enc.as_deref().unwrap_or(""),
        "totp_secret",
        &state.config.totp_key,
    )?;
    let codigo = qrcode::QrCode::new(totp::uri(&secreto, &usuario.email).as_bytes())?;
    let svg = codigo
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(220, 220)
        .build();
    Ok((
        [
            ("content-type", "image/svg+xml; charset=utf-8"),
            ("cache-control", "no-store"),
        ],
        svg,
    )
        .into_response())
}

// ---------------------------------------------------------------------------
// Registro y cuenta
// ---------------------------------------------------------------------------

pub async fn registro_get(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    if usuario_actual(&state, &session).await?.is_some() {
        return Ok(Redirect::to("/").into_response());
    }
    let base = base(&state, &session, None).await?;
    let contexto = combinar(base, serde_json::json!({ "nombre": "", "email": "" }));
    Ok(render(&state, "auth/registro.html", contexto)?.into_response())
}

pub async fn registro_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<RegistroForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let ip = crate::security::ip_cliente(&headers, state.config.trust_proxy);
    if !state
        .limite
        .permitir(&format!("registro:{ip}"), 5, Duration::from_secs(3600))
    {
        return Err(AppError::TooManyRequests);
    }

    let email = normalizar_email(&form.email);
    let nombre = limpiar_texto(&form.nombre, 80, false);
    let mut errores = Vec::new();
    if !email_valido(&email) {
        errores.push("Ingrese un correo electrónico válido.".to_string());
    }
    if !nombre_valido(&nombre) {
        errores.push("Ingrese un nombre válido (2 a 80 caracteres).".to_string());
    }
    if form.password != form.password2 {
        errores.push("Las contraseñas no coinciden.".to_string());
    }
    errores.extend(validar_password(&form.password, &email, &nombre));

    if errores.is_empty() {
        let existe = sqlx::query("SELECT 1 FROM usuarios WHERE email = ?")
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?
            .is_some();
        if existe {
            // Mensaje genérico para no confirmar la existencia de la cuenta.
            errores.push("No fue posible completar el registro con esos datos.".to_string());
            auditar(
                &state,
                None,
                Some(&email),
                "registro",
                "fallo",
                Some("usuario"),
                None,
                "Correo ya registrado",
                &headers,
            )
            .await;
        } else {
            let hash = hash_password(&form.password).await?;
            let user_id =
                crate::usuarios::crear(&state.pool, &email, &nombre, &hash, "cliente").await?;
            auditar(
                &state,
                None,
                Some(&email),
                "registro",
                "ok",
                Some("usuario"),
                Some(&user_id.to_string()),
                "Cuenta de cliente creada",
                &headers,
            )
            .await;
            preparar_pendiente(&session, user_id, "/").await?;
            flash(
                &session,
                "info",
                "Cuenta creada. Configure ahora su segundo factor (TOTP).",
            )
            .await?;
            return Ok(Redirect::to("/auth/totp/configurar").into_response());
        }
    }

    for error in errores {
        flash(&session, "error", error).await?;
    }
    let base = base(&state, &session, None).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "nombre": form.nombre, "email": form.email }),
    );
    let html = render(&state, "auth/registro.html", contexto)?;
    Ok((StatusCode::BAD_REQUEST, html).into_response())
}

pub async fn cuenta_get(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_usuario(&state, &session, "/auth/cuenta").await?;
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "usuario": crate::models::UsuarioVista::from(&usuario) }),
    );
    Ok(render(&state, "auth/cuenta.html", contexto)?.into_response())
}

pub async fn cuenta_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<CuentaForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, "/auth/cuenta").await?;
    let mut errores = Vec::new();

    if !verificar_password(&form.password_actual, &usuario.password_hash).await {
        errores.push("La contraseña actual no es correcta.".to_string());
        auditar(
            &state,
            Some(&usuario),
            None,
            "cambio_password",
            "fallo",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Contraseña actual incorrecta",
            &headers,
        )
        .await;
    }
    if form.password_nueva != form.password_confirmacion {
        errores.push("La nueva contraseña y su confirmación no coinciden.".to_string());
    }
    errores.extend(validar_password(
        &form.password_nueva,
        &usuario.email,
        &usuario.nombre,
    ));
    if !form.password_nueva.is_empty()
        && verificar_password(&form.password_nueva, &usuario.password_hash).await
    {
        errores.push("La nueva contraseña debe ser diferente de la actual.".to_string());
    }

    if errores.is_empty() {
        let hash = hash_password(&form.password_nueva).await?;
        let nueva_version = usuario.session_version + 1;
        sqlx::query(
            "UPDATE usuarios SET password_hash = ?, session_version = ?, actualizado_en = ? WHERE id = ?",
        )
        .bind(hash)
        .bind(nueva_version)
        .bind(crate::security::ahora_iso())
        .bind(usuario.id)
        .execute(&state.pool)
        .await?;
        session
            .insert("session_version", nueva_version)
            .await
            .map_err(AppError::interno)?;
        auditar(
            &state,
            Some(&usuario),
            None,
            "cambio_password",
            "ok",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Contraseña actualizada; sesiones previas invalidadas",
            &headers,
        )
        .await;
        flash(
            &session,
            "success",
            "Contraseña actualizada. Las demás sesiones fueron invalidadas.",
        )
        .await?;
        return Ok(Redirect::to("/auth/cuenta").into_response());
    }

    for error in errores {
        flash(&session, "error", error).await?;
    }
    let base = base(&state, &session, Some(&usuario)).await?;
    let html = render(&state, "auth/cuenta.html", base)?;
    Ok((StatusCode::BAD_REQUEST, html).into_response())
}

pub async fn logout(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<LogoutForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    if let Some(usuario) = usuario_actual(&state, &session).await? {
        auditar(
            &state,
            Some(&usuario),
            None,
            "logout",
            "ok",
            Some("usuario"),
            Some(&usuario.id.to_string()),
            "Cierre de sesión",
            &headers,
        )
        .await;
    }
    session.clear().await;
    let _ = session.delete().await;
    Ok(Redirect::to("/").into_response())
}
