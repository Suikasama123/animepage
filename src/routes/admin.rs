use std::time::Duration;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use chrono::{NaiveDate, Utc};
use serde::Deserialize;
use sqlx::Row;
use tower_sessions::Session;

use crate::{
    constants::{es_transicion_valida, ESTADOS, ROLES},
    error::{AppError, AppResult},
    models::{EventoAuditoria, PedidoResumen, Producto, Usuario},
    security::{
        auditar, celda_csv, email_valido, entero_rango, flash, hash_password, limpiar_texto,
        nombre_valido, normalizar_email, requerir_rol, validar_password,
    },
    state::AppState,
    templates::{base, combinar, render},
};

const STAFF: &[&str] = &["vendedor", "administrador"];
const POR_PAGINA: i64 = 25;

// ---------------------------------------------------------------------------
// Formularios
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CsrfForm {
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct ProductoForm {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub categoria: String,
    pub precio: String,
    pub stock: String,
    pub imagen_url: Option<String>,
    pub activo: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct PedidoEstadoForm {
    pub estado: String,
    pub motivo: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UsuarioNuevoForm {
    pub email: String,
    pub nombre: String,
    pub rol: String,
    pub password: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UsuarioRolForm {
    pub rol: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UsuarioPasswordForm {
    pub password: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct AuditoriaQuery {
    pub accion: Option<String>,
    pub actor: Option<String>,
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub pagina: Option<i64>,
}

// ---------------------------------------------------------------------------
// Panel
// ---------------------------------------------------------------------------

pub async fn panel(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        &["vendedor", "administrador", "auditor"],
        "/admin",
    )
    .await?;

    let productos: i64 = sqlx::query("SELECT COUNT(*) AS n FROM productos WHERE activo = 1")
        .fetch_one(&state.pool)
        .await?
        .get("n");
    let pendientes: i64 =
        sqlx::query("SELECT COUNT(*) AS n FROM pedidos WHERE estado = 'pendiente'")
            .fetch_one(&state.pool)
            .await?
            .get("n");
    let usuarios: i64 = sqlx::query("SELECT COUNT(*) AS n FROM usuarios WHERE activo = 1")
        .fetch_one(&state.pool)
        .await?
        .get("n");
    let inicio = format!("{}T00:00:00", Utc::now().format("%Y-%m-%d"));
    let eventos: i64 = sqlx::query("SELECT COUNT(*) AS n FROM auditoria WHERE ts >= ?")
        .bind(inicio)
        .fetch_one(&state.pool)
        .await?
        .get("n");

    let ultimos_pedidos = sqlx::query(
        "SELECT p.id, p.referencia, p.estado, p.total_centavos, p.creado_en, u.email AS cliente_email
         FROM pedidos p JOIN usuarios u ON u.id = p.usuario_id
         ORDER BY p.creado_en DESC LIMIT 5",
    )
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(PedidoResumen::desde_fila)
    .collect::<Vec<_>>();

    let ultimos_eventos = sqlx::query(
        "SELECT id, ts, actor_email, accion, resultado, entidad, entidad_id, ip, detalle
         FROM auditoria ORDER BY id DESC LIMIT 8",
    )
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(EventoAuditoria::desde_fila)
    .collect::<Vec<_>>();

    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "metricas": {
                "productos": productos,
                "pendientes": pendientes,
                "usuarios": usuarios,
                "eventos": eventos,
            },
            "ultimos_pedidos": ultimos_pedidos,
            "ultimos_eventos": ultimos_eventos,
        }),
    );
    Ok(render(&state, "admin/panel.html", contexto)?.into_response())
}

// ---------------------------------------------------------------------------
// Productos
// ---------------------------------------------------------------------------

fn parsear_precio(texto: &str) -> Option<i64> {
    let limpio = texto.trim().replace(',', ".");
    if limpio.is_empty() || limpio.matches('.').count() > 1 {
        return None;
    }
    let partes: Vec<&str> = limpio.split('.').collect();
    let entero = partes[0].parse::<i64>().ok()?;
    let decimales = match partes.get(1) {
        None => 0,
        Some(frac) => match frac.len() {
            0 => 0,
            1 => frac.parse::<i64>().ok()? * 10,
            2 => frac.parse::<i64>().ok()?,
            _ => return None,
        },
    };
    let centavos = entero.checked_mul(100)?.checked_add(decimales)?;
    (0..=100_000_000).contains(&centavos).then_some(centavos)
}

fn datos_producto(form: &ProductoForm) -> (serde_json::Value, Vec<String>) {
    let nombre = limpiar_texto(&form.nombre, 120, false);
    let descripcion = limpiar_texto(form.descripcion.as_deref().unwrap_or(""), 1000, true);
    let categoria = limpiar_texto(&form.categoria, 60, false);
    let imagen = limpiar_texto(form.imagen_url.as_deref().unwrap_or(""), 300, false);
    let stock = entero_rango(&form.stock, 0, 100_000);
    let activo = if form.activo.as_deref() == Some("on") {
        1
    } else {
        0
    };
    let precio = parsear_precio(&form.precio);

    let mut errores = Vec::new();
    if nombre.chars().count() < 2 {
        errores.push("El nombre debe tener al menos 2 caracteres.".to_string());
    }
    if !(2..=60).contains(&categoria.chars().count()) {
        errores.push("Indique una categoría válida.".to_string());
    }
    if stock.is_none() {
        errores.push("El stock debe ser un entero entre 0 y 100000.".to_string());
    }
    if !imagen.is_empty() && !imagen.starts_with("/static/") {
        errores.push("La imagen debe ser una ruta local /static/...".to_string());
    }
    if precio.is_none() {
        errores.push("El precio debe ser positivo, con hasta dos decimales.".to_string());
    }

    let datos = serde_json::json!({
        "id": 0,
        "nombre": nombre,
        "descripcion": descripcion,
        "categoria": categoria,
        "precio_centavos": precio,
        "stock": stock,
        "imagen_url": imagen,
        "activo": activo,
        "precio_texto": form.precio,
        "stock_texto": form.stock,
    });
    (datos, errores)
}

pub async fn productos(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<AuditoriaQuery>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        STAFF,
        "/admin/productos",
    )
    .await?;
    let busqueda = limpiar_texto(query.accion.as_deref().unwrap_or(""), 80, false);
    let patron = if busqueda.is_empty() {
        "%".to_string()
    } else {
        format!("%{}%", busqueda.replace('%', "\\%").replace('_', "\\_"))
    };
    let filas = sqlx::query(
        "SELECT id, nombre, descripcion, categoria, precio_centavos, stock, imagen_url,
                activo, creado_en, actualizado_en
         FROM productos WHERE nombre LIKE ? ESCAPE '\\'
         ORDER BY nombre COLLATE NOCASE",
    )
    .bind(patron)
    .fetch_all(&state.pool)
    .await?;
    let productos: Vec<Producto> = filas.iter().map(Producto::desde_fila).collect();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "productos": productos, "busqueda": busqueda }),
    );
    Ok(render(&state, "admin/productos.html", contexto)?.into_response())
}

pub async fn producto_nuevo_get(
    State(state): State<AppState>,
    session: Session,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        STAFF,
        "/admin/productos/nuevo",
    )
    .await?;
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "producto": {
                "id": 0, "nombre": "", "descripcion": "", "categoria": "",
                "precio_centavos": null, "stock": 0, "imagen_url": "", "activo": 1,
                "precio_texto": "", "stock_texto": "0"
            },
            "modo": "nuevo",
        }),
    );
    Ok(render(&state, "admin/producto_form.html", contexto)?.into_response())
}

pub async fn producto_nuevo_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<ProductoForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(&state, &session, &headers, STAFF, "/admin/productos/nuevo").await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let (datos, errores) = datos_producto(&form);
    if errores.is_empty() {
        let resultado = sqlx::query(
            "INSERT INTO productos
                (nombre, descripcion, categoria, precio_centavos, stock, imagen_url, activo)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(datos["nombre"].as_str().unwrap_or(""))
        .bind(datos["descripcion"].as_str().unwrap_or(""))
        .bind(datos["categoria"].as_str().unwrap_or(""))
        .bind(datos["precio_centavos"].as_i64().unwrap_or(0))
        .bind(datos["stock"].as_i64().unwrap_or(0))
        .bind(datos["imagen_url"].as_str().unwrap_or(""))
        .bind(datos["activo"].as_i64().unwrap_or(0))
        .execute(&state.pool)
        .await?;
        auditar(
            &state,
            Some(&usuario),
            None,
            "producto_creado",
            "ok",
            Some("producto"),
            Some(&resultado.last_insert_rowid().to_string()),
            &format!("Producto «{}»", datos["nombre"].as_str().unwrap_or("")),
            &headers,
        )
        .await;
        flash(&session, "success", "Producto creado correctamente.").await?;
        return Ok(Redirect::to("/admin/productos").into_response());
    }

    for error in errores {
        flash(&session, "error", error).await?;
    }
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "producto": datos, "modo": "nuevo" }),
    );
    let html = render(&state, "admin/producto_form.html", contexto)?;
    Ok((StatusCode::BAD_REQUEST, html).into_response())
}

pub async fn producto_editar_get(
    State(state): State<AppState>,
    session: Session,
    Path(producto_id): Path<i64>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        STAFF,
        &format!("/admin/productos/{producto_id}/editar"),
    )
    .await?;
    let fila = sqlx::query(
        "SELECT id, nombre, descripcion, categoria, precio_centavos, stock, imagen_url,
                activo, creado_en, actualizado_en
         FROM productos WHERE id = ?",
    )
    .bind(producto_id)
    .fetch_optional(&state.pool)
    .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let producto = Producto::desde_fila(&fila);
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "producto": producto,
            "modo": "editar",
            "precio_texto": format!("{:.2}", producto.precio_centavos as f64 / 100.0),
            "stock_texto": producto.stock.to_string(),
        }),
    );
    Ok(render(&state, "admin/producto_form.html", contexto)?.into_response())
}

pub async fn producto_editar_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(producto_id): Path<i64>,
    Form(form): Form<ProductoForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        STAFF,
        &format!("/admin/productos/{producto_id}/editar"),
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let (datos, errores) = datos_producto(&form);
    if errores.is_empty() {
        sqlx::query(
            "UPDATE productos SET nombre = ?, descripcion = ?, categoria = ?,
                precio_centavos = ?, stock = ?, imagen_url = ?, activo = ?, actualizado_en = ?
             WHERE id = ?",
        )
        .bind(datos["nombre"].as_str().unwrap_or(""))
        .bind(datos["descripcion"].as_str().unwrap_or(""))
        .bind(datos["categoria"].as_str().unwrap_or(""))
        .bind(datos["precio_centavos"].as_i64().unwrap_or(0))
        .bind(datos["stock"].as_i64().unwrap_or(0))
        .bind(datos["imagen_url"].as_str().unwrap_or(""))
        .bind(datos["activo"].as_i64().unwrap_or(0))
        .bind(crate::security::ahora_iso())
        .bind(producto_id)
        .execute(&state.pool)
        .await?;
        auditar(
            &state,
            Some(&usuario),
            None,
            "producto_actualizado",
            "ok",
            Some("producto"),
            Some(&producto_id.to_string()),
            &format!("Producto «{}»", datos["nombre"].as_str().unwrap_or("")),
            &headers,
        )
        .await;
        flash(&session, "success", "Producto actualizado.").await?;
        return Ok(Redirect::to("/admin/productos").into_response());
    }

    for error in errores {
        flash(&session, "error", error).await?;
    }
    let base = base(&state, &session, Some(&usuario)).await?;
    let mut datos = datos;
    datos["id"] = serde_json::json!(producto_id);
    let contexto = combinar(
        base,
        serde_json::json!({ "producto": datos, "modo": "editar" }),
    );
    let html = render(&state, "admin/producto_form.html", contexto)?;
    Ok((StatusCode::BAD_REQUEST, html).into_response())
}

pub async fn producto_estado(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(producto_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        STAFF,
        &format!("/admin/productos/{producto_id}/estado"),
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT id, nombre, activo FROM productos WHERE id = ?")
        .bind(producto_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let activo: i64 = fila.get("activo");
    let nombre: String = fila.get("nombre");
    let nuevo = if activo == 1 { 0 } else { 1 };
    sqlx::query("UPDATE productos SET activo = ?, actualizado_en = ? WHERE id = ?")
        .bind(nuevo)
        .bind(crate::security::ahora_iso())
        .bind(producto_id)
        .execute(&state.pool)
        .await?;
    auditar(
        &state,
        Some(&usuario),
        None,
        "producto_estado",
        "ok",
        Some("producto"),
        Some(&producto_id.to_string()),
        &format!(
            "Producto «{nombre}» {}",
            if nuevo == 1 {
                "activado"
            } else {
                "desactivado"
            }
        ),
        &headers,
    )
    .await;
    flash(&session, "success", "Estado del producto actualizado.").await?;
    Ok(Redirect::to("/admin/productos").into_response())
}

// ---------------------------------------------------------------------------
// Pedidos
// ---------------------------------------------------------------------------

pub async fn pedidos(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<AuditoriaQuery>,
) -> AppResult<Response> {
    let usuario =
        requerir_rol(&state, &session, &HeaderMap::new(), STAFF, "/admin/pedidos").await?;
    let estado = limpiar_texto(query.accion.as_deref().unwrap_or(""), 20, false);
    let estado = if ESTADOS.contains(&estado.as_str()) {
        estado
    } else {
        String::new()
    };
    let busqueda = limpiar_texto(query.actor.as_deref().unwrap_or(""), 40, false);
    let patron = if busqueda.is_empty() {
        "%".to_string()
    } else {
        format!("%{}%", busqueda.replace('%', "\\%").replace('_', "\\_"))
    };

    let filas = sqlx::query(
        "SELECT p.id, p.referencia, p.estado, p.total_centavos, p.creado_en, u.email AS cliente_email
         FROM pedidos p JOIN usuarios u ON u.id = p.usuario_id
         WHERE (? = '' OR p.estado = ?) AND p.referencia LIKE ? ESCAPE '\\'
         ORDER BY p.creado_en DESC LIMIT 100",
    )
    .bind(&estado)
    .bind(&estado)
    .bind(patron)
    .fetch_all(&state.pool)
    .await?;
    let pedidos: Vec<PedidoResumen> = filas.iter().map(PedidoResumen::desde_fila).collect();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "pedidos": pedidos,
            "estado": estado,
            "busqueda": busqueda,
            "estados": ESTADOS,
        }),
    );
    Ok(render(&state, "admin/pedidos.html", contexto)?.into_response())
}

pub async fn pedido_estado(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(referencia): Path<String>,
    Form(form): Form<PedidoEstadoForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        STAFF,
        &format!("/admin/pedidos/{referencia}/estado"),
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    if !ESTADOS.contains(&form.estado.as_str()) {
        return Err(AppError::BadRequest("Estado inválido.".into()));
    }
    let fila = sqlx::query("SELECT id, estado FROM pedidos WHERE referencia = ?")
        .bind(&referencia)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let pedido_id: i64 = fila.get("id");
    let actual: String = fila.get("estado");
    if form.estado == actual {
        flash(&session, "info", "El pedido ya se encuentra en ese estado.").await?;
        return Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response());
    }
    if !es_transicion_valida(&actual, &form.estado) {
        flash(
            &session,
            "error",
            format!("Transición no permitida: {actual} → {}.", form.estado),
        )
        .await?;
        auditar(
            &state,
            Some(&usuario),
            None,
            "pedido_estado",
            "denegado",
            Some("pedido"),
            Some(&pedido_id.to_string()),
            &format!("Transición no permitida {actual} → {}", form.estado),
            &headers,
        )
        .await;
        return Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response());
    }

    let motivo = limpiar_texto(form.motivo.as_deref().unwrap_or(""), 200, false);
    let mut tx = state.pool.begin().await?;
    if form.estado == "cancelado" {
        let items =
            sqlx::query("SELECT producto_id, cantidad FROM pedido_items WHERE pedido_id = ?")
                .bind(pedido_id)
                .fetch_all(&mut *tx)
                .await?;
        for item in items {
            let producto_id: i64 = item.get("producto_id");
            let cantidad: i64 = item.get("cantidad");
            sqlx::query("UPDATE productos SET stock = stock + ? WHERE id = ?")
                .bind(cantidad)
                .bind(producto_id)
                .execute(&mut *tx)
                .await?;
        }
    }
    sqlx::query("UPDATE pedidos SET estado = ?, actualizado_en = ? WHERE id = ?")
        .bind(&form.estado)
        .bind(crate::security::ahora_iso())
        .bind(pedido_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    auditar(
        &state,
        Some(&usuario),
        None,
        "pedido_estado",
        "ok",
        Some("pedido"),
        Some(&pedido_id.to_string()),
        &format!(
            "{actual} → {}{}",
            form.estado,
            if motivo.is_empty() {
                String::new()
            } else {
                format!("; motivo: {motivo}")
            }
        ),
        &headers,
    )
    .await;
    flash(
        &session,
        "success",
        format!("Pedido actualizado a «{}».", form.estado),
    )
    .await?;
    Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response())
}

// ---------------------------------------------------------------------------
// Usuarios
// ---------------------------------------------------------------------------

async fn ultimo_admin_activo(state: &AppState, excluir: Option<i64>) -> AppResult<bool> {
    let n: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM usuarios
         WHERE rol = 'administrador' AND activo = 1 AND id <> ?",
    )
    .bind(excluir.unwrap_or(0))
    .fetch_one(&state.pool)
    .await?
    .get("n");
    Ok(n > 0)
}

pub async fn usuarios(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    let filas = sqlx::query(
        "SELECT id, email, nombre, password_hash, rol, activo, totp_secret_enc,
                totp_habilitado, totp_ultimo_paso, intentos_fallidos, bloqueado_hasta,
                session_version, creado_en
         FROM usuarios ORDER BY rol, email",
    )
    .fetch_all(&state.pool)
    .await?;
    let usuarios: Vec<crate::models::UsuarioVista> = filas
        .iter()
        .map(|fila| crate::models::UsuarioVista::from(&Usuario::desde_fila(fila)))
        .collect();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "usuarios": usuarios, "roles": ROLES }),
    );
    Ok(render(&state, "admin/usuarios.html", contexto)?.into_response())
}

pub async fn usuario_nuevo_get(
    State(state): State<AppState>,
    session: Session,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        &["administrador"],
        "/admin/usuarios/nuevo",
    )
    .await?;
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "roles": ROLES, "email": "", "nombre": "" }),
    );
    Ok(render(&state, "admin/usuario_form.html", contexto)?.into_response())
}

pub async fn usuario_nuevo_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<UsuarioNuevoForm>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios/nuevo",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let email = normalizar_email(&form.email);
    let nombre = limpiar_texto(&form.nombre, 80, false);
    let mut errores = Vec::new();
    if !email_valido(&email) {
        errores.push("Correo electrónico inválido.".to_string());
    }
    if !nombre_valido(&nombre) {
        errores.push("Nombre inválido.".to_string());
    }
    if !ROLES.contains(&form.rol.as_str()) {
        errores.push("Rol inválido.".to_string());
    }
    errores.extend(validar_password(&form.password, &email, &nombre));
    if sqlx::query("SELECT 1 FROM usuarios WHERE email = ?")
        .bind(&email)
        .fetch_optional(&state.pool)
        .await?
        .is_some()
    {
        errores.push("Ya existe una cuenta con ese correo.".to_string());
    }

    if errores.is_empty() {
        let hash = hash_password(&form.password).await?;
        let user_id =
            crate::usuarios::crear(&state.pool, &email, &nombre, &hash, &form.rol).await?;
        auditar(
            &state,
            Some(&usuario),
            None,
            "usuario_creado",
            "ok",
            Some("usuario"),
            Some(&user_id.to_string()),
            &format!("Rol {}; correo {email}", form.rol),
            &headers,
        )
        .await;
        flash(
            &session,
            "success",
            "Usuario creado. Al primer ingreso deberá configurar TOTP.",
        )
        .await?;
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }

    for error in errores {
        flash(&session, "error", error).await?;
    }
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({ "roles": ROLES, "email": form.email, "nombre": form.nombre }),
    );
    let html = render(&state, "admin/usuario_form.html", contexto)?;
    Ok((StatusCode::BAD_REQUEST, html).into_response())
}

pub async fn usuario_rol(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
    Form(form): Form<UsuarioRolForm>,
) -> AppResult<Response> {
    let administrador = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    if !ROLES.contains(&form.rol.as_str()) {
        return Err(AppError::BadRequest("Rol inválido.".into()));
    }
    if user_id == administrador.id {
        flash(
            &session,
            "error",
            "No puede cambiar su propio rol (separación de funciones).",
        )
        .await?;
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }
    let fila = sqlx::query("SELECT id, email, rol, activo FROM usuarios WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let rol_actual: String = fila.get("rol");
    let email: String = fila.get("email");
    if rol_actual == "administrador"
        && form.rol != "administrador"
        && !ultimo_admin_activo(&state, Some(user_id)).await?
    {
        flash(
            &session,
            "error",
            "No puede degradar al último administrador activo.",
        )
        .await?;
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }
    sqlx::query("UPDATE usuarios SET rol = ?, actualizado_en = ? WHERE id = ?")
        .bind(&form.rol)
        .bind(crate::security::ahora_iso())
        .bind(user_id)
        .execute(&state.pool)
        .await?;
    auditar(
        &state,
        Some(&administrador),
        None,
        "usuario_rol",
        "ok",
        Some("usuario"),
        Some(&user_id.to_string()),
        &format!("{rol_actual} → {} ({email})", form.rol),
        &headers,
    )
    .await;
    flash(
        &session,
        "success",
        "Rol actualizado. El cambio se aplica de inmediato en el servidor.",
    )
    .await?;
    Ok(Redirect::to("/admin/usuarios").into_response())
}

pub async fn usuario_estado(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let administrador = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    if user_id == administrador.id {
        flash(&session, "error", "No puede desactivar su propia cuenta.").await?;
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }
    let fila = sqlx::query("SELECT id, email, rol, activo FROM usuarios WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let rol: String = fila.get("rol");
    let activo: i64 = fila.get("activo");
    let email: String = fila.get("email");
    let nuevo = if activo == 1 { 0 } else { 1 };
    if nuevo == 0 && rol == "administrador" && !ultimo_admin_activo(&state, Some(user_id)).await? {
        flash(
            &session,
            "error",
            "No puede desactivar al último administrador activo.",
        )
        .await?;
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }
    sqlx::query(
        "UPDATE usuarios SET activo = ?, session_version = session_version + 1,
            actualizado_en = ? WHERE id = ?",
    )
    .bind(nuevo)
    .bind(crate::security::ahora_iso())
    .bind(user_id)
    .execute(&state.pool)
    .await?;
    auditar(
        &state,
        Some(&administrador),
        None,
        "usuario_estado",
        "ok",
        Some("usuario"),
        Some(&user_id.to_string()),
        &format!(
            "{email} {}",
            if nuevo == 1 {
                "activado"
            } else {
                "desactivado"
            }
        ),
        &headers,
    )
    .await;
    flash(
        &session,
        "success",
        "Estado de la cuenta actualizado; sus sesiones fueron invalidadas.",
    )
    .await?;
    Ok(Redirect::to("/admin/usuarios").into_response())
}

pub async fn usuario_password(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
    Form(form): Form<UsuarioPasswordForm>,
) -> AppResult<Response> {
    let administrador = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT id, email, nombre FROM usuarios WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let email: String = fila.get("email");
    let nombre: String = fila.get("nombre");
    let errores = validar_password(&form.password, &email, &nombre);
    if !errores.is_empty() {
        for error in errores {
            flash(&session, "error", error).await?;
        }
        return Ok(Redirect::to("/admin/usuarios").into_response());
    }
    let hash = hash_password(&form.password).await?;
    sqlx::query(
        "UPDATE usuarios SET password_hash = ?, session_version = session_version + 1,
            intentos_fallidos = 0, bloqueado_hasta = NULL, actualizado_en = ? WHERE id = ?",
    )
    .bind(hash)
    .bind(crate::security::ahora_iso())
    .bind(user_id)
    .execute(&state.pool)
    .await?;
    auditar(
        &state,
        Some(&administrador),
        None,
        "usuario_password_reset",
        "ok",
        Some("usuario"),
        Some(&user_id.to_string()),
        &format!("Contraseña temporal asignada a {email}; sesiones invalidadas"),
        &headers,
    )
    .await;
    flash(
        &session,
        "success",
        "Contraseña restablecida. Comunique la clave temporal por un canal seguro.",
    )
    .await?;
    Ok(Redirect::to("/admin/usuarios").into_response())
}

pub async fn usuario_totp_reset(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let administrador = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT id, email FROM usuarios WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let email: String = fila.get("email");
    sqlx::query(
        "UPDATE usuarios SET totp_secret_enc = NULL, totp_habilitado = 0,
            totp_ultimo_paso = NULL, session_version = session_version + 1,
            actualizado_en = ? WHERE id = ?",
    )
    .bind(crate::security::ahora_iso())
    .bind(user_id)
    .execute(&state.pool)
    .await?;
    auditar(
        &state,
        Some(&administrador),
        None,
        "usuario_totp_reset",
        "ok",
        Some("usuario"),
        Some(&user_id.to_string()),
        &format!("TOTP reiniciado para {email}; deberá reenrolarse"),
        &headers,
    )
    .await;
    flash(
        &session,
        "warning",
        "Segundo factor reiniciado. El usuario deberá configurarlo en su próximo ingreso.",
    )
    .await?;
    Ok(Redirect::to("/admin/usuarios").into_response())
}

pub async fn usuario_desbloquear(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    let administrador = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador"],
        "/admin/usuarios",
    )
    .await?;
    crate::security::validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let fila = sqlx::query("SELECT id, email FROM usuarios WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let email: String = fila.get("email");
    sqlx::query("UPDATE usuarios SET intentos_fallidos = 0, bloqueado_hasta = NULL WHERE id = ?")
        .bind(user_id)
        .execute(&state.pool)
        .await?;
    auditar(
        &state,
        Some(&administrador),
        None,
        "usuario_desbloqueado",
        "ok",
        Some("usuario"),
        Some(&user_id.to_string()),
        &format!("Bloqueo retirado a {email}"),
        &headers,
    )
    .await;
    flash(&session, "success", "Cuenta desbloqueada.").await?;
    Ok(Redirect::to("/admin/usuarios").into_response())
}

// ---------------------------------------------------------------------------
// Auditoría
// ---------------------------------------------------------------------------

fn filtros_auditoria(
    query: &AuditoriaQuery,
) -> AppResult<(String, String, String, String, String, String)> {
    let accion = limpiar_texto(query.accion.as_deref().unwrap_or(""), 80, false);
    let actor = limpiar_texto(query.actor.as_deref().unwrap_or(""), 254, false);
    let desde = limpiar_texto(query.desde.as_deref().unwrap_or(""), 10, false);
    let hasta = limpiar_texto(query.hasta.as_deref().unwrap_or(""), 10, false);
    if !desde.is_empty() && NaiveDate::parse_from_str(&desde, "%Y-%m-%d").is_err() {
        return Err(AppError::BadRequest("Fecha desde inválida.".into()));
    }
    if !hasta.is_empty() && NaiveDate::parse_from_str(&hasta, "%Y-%m-%d").is_err() {
        return Err(AppError::BadRequest("Fecha hasta inválida.".into()));
    }
    let desde_ts = if desde.is_empty() {
        String::new()
    } else {
        format!("{desde}T00:00:00")
    };
    let hasta_ts = if hasta.is_empty() {
        String::new()
    } else {
        format!("{hasta}T23:59:59.999Z")
    };
    Ok((accion, actor, desde, hasta, desde_ts, hasta_ts))
}

pub async fn auditoria(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<AuditoriaQuery>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &HeaderMap::new(),
        &["administrador", "auditor"],
        "/admin/auditoria",
    )
    .await?;
    let (accion, actor, desde, hasta, desde_ts, hasta_ts) = filtros_auditoria(&query)?;
    let pagina = query.pagina.unwrap_or(1).clamp(1, 100_000);
    let patron_actor = format!("%{actor}%");

    let total: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM auditoria
         WHERE (? = '' OR accion = ?) AND actor_email LIKE ? ESCAPE '\\'
           AND (? = '' OR ts >= ?) AND (? = '' OR ts <= ?)",
    )
    .bind(&accion)
    .bind(&accion)
    .bind(&patron_actor)
    .bind(&desde_ts)
    .bind(&desde_ts)
    .bind(&hasta_ts)
    .bind(&hasta_ts)
    .fetch_one(&state.pool)
    .await?
    .get("n");

    let filas = sqlx::query(
        "SELECT id, ts, actor_email, accion, resultado, entidad, entidad_id, ip, detalle
         FROM auditoria
         WHERE (? = '' OR accion = ?) AND actor_email LIKE ? ESCAPE '\\'
           AND (? = '' OR ts >= ?) AND (? = '' OR ts <= ?)
         ORDER BY id DESC LIMIT ? OFFSET ?",
    )
    .bind(&accion)
    .bind(&accion)
    .bind(&patron_actor)
    .bind(&desde_ts)
    .bind(&desde_ts)
    .bind(&hasta_ts)
    .bind(&hasta_ts)
    .bind(POR_PAGINA)
    .bind((pagina - 1) * POR_PAGINA)
    .fetch_all(&state.pool)
    .await?;
    let eventos: Vec<EventoAuditoria> = filas.iter().map(EventoAuditoria::desde_fila).collect();
    let acciones = sqlx::query("SELECT DISTINCT accion FROM auditoria ORDER BY accion")
        .fetch_all(&state.pool)
        .await?
        .iter()
        .map(|fila| fila.get::<String, _>("accion"))
        .collect::<Vec<_>>();
    let paginas = ((total + POR_PAGINA - 1) / POR_PAGINA).max(1);

    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "eventos": eventos,
            "acciones": acciones,
            "accion": accion,
            "actor": actor,
            "desde": desde,
            "hasta": hasta,
            "pagina": pagina,
            "paginas": paginas,
            "total": total,
        }),
    );
    Ok(render(&state, "admin/auditoria.html", contexto)?.into_response())
}

fn campo_csv(valor: &str) -> String {
    let valor = celda_csv(valor);
    if valor.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", valor.replace('"', "\"\""))
    } else {
        valor
    }
}

pub async fn auditoria_csv(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Query(query): Query<AuditoriaQuery>,
) -> AppResult<Response> {
    let usuario = requerir_rol(
        &state,
        &session,
        &headers,
        &["administrador", "auditor"],
        "/admin/auditoria/export.csv",
    )
    .await?;
    let (accion, actor, _desde, _hasta, desde_ts, hasta_ts) = filtros_auditoria(&query)?;
    let filas = sqlx::query(
        "SELECT ts, actor_email, accion, resultado, entidad, entidad_id, ip, detalle
         FROM auditoria
         WHERE (? = '' OR accion = ?) AND actor_email LIKE ? ESCAPE '\\'
           AND (? = '' OR ts >= ?) AND (? = '' OR ts <= ?)
         ORDER BY id DESC LIMIT 10000",
    )
    .bind(&accion)
    .bind(&accion)
    .bind(format!("%{actor}%"))
    .bind(&desde_ts)
    .bind(&desde_ts)
    .bind(&hasta_ts)
    .bind(&hasta_ts)
    .fetch_all(&state.pool)
    .await?;

    let mut salida = String::from("fecha,actor,accion,resultado,entidad,entidad_id,ip,detalle\n");
    for fila in &filas {
        let valores = [
            fila.get::<String, _>("ts"),
            fila.get::<String, _>("actor_email"),
            fila.get::<String, _>("accion"),
            fila.get::<String, _>("resultado"),
            fila.get::<Option<String>, _>("entidad").unwrap_or_default(),
            fila.get::<Option<String>, _>("entidad_id")
                .unwrap_or_default(),
            fila.get::<String, _>("ip"),
            fila.get::<String, _>("detalle"),
        ];
        let linea = valores
            .iter()
            .map(|valor| campo_csv(valor))
            .collect::<Vec<_>>()
            .join(",");
        salida.push_str(&linea);
        salida.push('\n');
    }

    auditar(
        &state,
        Some(&usuario),
        None,
        "auditoria_exportada",
        "ok",
        Some("auditoria"),
        None,
        &format!(
            "Exportados {} eventos (filtros: accion={}, actor={})",
            filas.len(),
            if accion.is_empty() { "*" } else { &accion },
            if actor.is_empty() { "*" } else { &actor }
        ),
        &headers,
    )
    .await;

    let nombre = format!("auditoria-{}.csv", Utc::now().format("%Y%m%d-%H%M%S"));
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename={nombre}"),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        salida,
    )
        .into_response())
}

// Evita advertencias por imports usados solo en algunos formularios.
#[allow(dead_code)]
fn _tipos(_: Duration) {}
