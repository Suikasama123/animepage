use std::{
    collections::{BTreeMap, HashMap},
    time::Duration,
};

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Form,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use tower_sessions::Session;

use crate::{
    cart,
    constants::transiciones,
    crypto::{bytes_aleatorios, cifrar, descifrar},
    error::{AppError, AppResult},
    models::{ItemPedido, Pedido, PedidoResumen, Producto, ProductoBreve},
    security::{
        auditar, entero_rango, es_staff, flash, limpiar_texto, requerir_usuario, seguro_redirect,
        telefono_valido, usuario_actual, validar_csrf,
    },
    state::AppState,
    templates::{base, combinar, render},
};

const POR_PAGINA: i64 = 12;

#[derive(Debug, Deserialize)]
pub struct CatalogoQuery {
    pub q: Option<String>,
    pub categoria: Option<String>,
    pub pagina: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AgregarForm {
    pub producto_id: i64,
    pub cantidad: Option<i64>,
    pub volver: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CsrfForm {
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CheckoutForm {
    pub direccion: String,
    pub telefono: String,
    pub notas: Option<String>,
    pub csrf_token: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ItemCarrito {
    pub producto: ProductoBreve,
    pub cantidad: i64,
    pub subtotal_centavos: i64,
    pub disponible: bool,
}

fn escapar_like(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

async fn categorias(state: &AppState) -> AppResult<Vec<String>> {
    let filas =
        sqlx::query("SELECT DISTINCT categoria FROM productos WHERE activo = 1 ORDER BY categoria")
            .fetch_all(&state.pool)
            .await?;
    Ok(filas.iter().map(|fila| fila.get("categoria")).collect())
}

async fn items_carrito(state: &AppState, session: &Session) -> AppResult<(Vec<ItemCarrito>, i64)> {
    let carrito = cart::leer(session).await?;
    let mut items = Vec::new();
    let mut total = 0i64;
    for (producto_id, cantidad) in carrito {
        let fila = sqlx::query(
            "SELECT id, nombre, precio_centavos, stock, imagen_url
             FROM productos WHERE id = ? AND activo = 1",
        )
        .bind(producto_id)
        .fetch_optional(&state.pool)
        .await?;
        let Some(fila) = fila else { continue };
        let producto = ProductoBreve::desde_fila(&fila);
        let subtotal = producto.precio_centavos * cantidad;
        total += subtotal;
        items.push(ItemCarrito {
            disponible: producto.stock >= cantidad,
            producto,
            cantidad,
            subtotal_centavos: subtotal,
        });
    }
    items.sort_by_key(|item| item.producto.nombre.to_lowercase());
    Ok((items, total))
}

// ---------------------------------------------------------------------------
// Catálogo
// ---------------------------------------------------------------------------

pub async fn catalogo(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<CatalogoQuery>,
) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let busqueda = limpiar_texto(query.q.as_deref().unwrap_or(""), 80, false);
    let categoria = limpiar_texto(query.categoria.as_deref().unwrap_or(""), 60, false);
    let pagina = query.pagina.unwrap_or(1).clamp(1, 10_000);
    let patron = if busqueda.is_empty() {
        "%".to_string()
    } else {
        format!("%{}%", escapar_like(&busqueda))
    };

    let total: i64 = sqlx::query(
        "SELECT COUNT(*) AS n FROM productos
         WHERE activo = 1
           AND (nombre LIKE ? ESCAPE '\\' OR descripcion LIKE ? ESCAPE '\\')
           AND (? = '' OR categoria = ?)",
    )
    .bind(&patron)
    .bind(&patron)
    .bind(&categoria)
    .bind(&categoria)
    .fetch_one(&state.pool)
    .await?
    .get("n");

    let filas = sqlx::query(
        "SELECT id, nombre, descripcion, categoria, precio_centavos, stock, imagen_url,
                activo, creado_en, actualizado_en
         FROM productos
         WHERE activo = 1
           AND (nombre LIKE ? ESCAPE '\\' OR descripcion LIKE ? ESCAPE '\\')
           AND (? = '' OR categoria = ?)
         ORDER BY nombre COLLATE NOCASE
         LIMIT ? OFFSET ?",
    )
    .bind(&patron)
    .bind(&patron)
    .bind(&categoria)
    .bind(&categoria)
    .bind(POR_PAGINA)
    .bind((pagina - 1) * POR_PAGINA)
    .fetch_all(&state.pool)
    .await?;
    let productos: Vec<Producto> = filas.iter().map(Producto::desde_fila).collect();
    let paginas = ((total + POR_PAGINA - 1) / POR_PAGINA).max(1);

    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "productos": productos,
            "categorias": categorias(&state).await?,
            "busqueda": busqueda,
            "categoria": categoria,
            "pagina": pagina,
            "paginas": paginas,
            "total": total,
            "cantidades": vec![1, 2, 3, 4, 5],
        }),
    );
    Ok(render(&state, "shop/catalogo.html", contexto)?.into_response())
}

pub async fn producto_detalle(
    State(state): State<AppState>,
    session: Session,
    Path(producto_id): Path<i64>,
) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let fila = sqlx::query(
        "SELECT id, nombre, descripcion, categoria, precio_centavos, stock, imagen_url,
                activo, creado_en, actualizado_en
         FROM productos WHERE id = ? AND activo = 1",
    )
    .bind(producto_id)
    .fetch_optional(&state.pool)
    .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let producto = Producto::desde_fila(&fila);
    let relacionados = sqlx::query(
        "SELECT id, nombre, precio_centavos, stock, imagen_url
         FROM productos WHERE activo = 1 AND categoria = ? AND id <> ?
         ORDER BY nombre COLLATE NOCASE LIMIT 4",
    )
    .bind(&producto.categoria)
    .bind(producto_id)
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(ProductoBreve::desde_fila)
    .collect::<Vec<_>>();

    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "producto": producto,
            "relacionados": relacionados,
            "cantidades": (1..=10).collect::<Vec<i64>>(),
            "volver": format!("/producto/{producto_id}"),
        }),
    );
    Ok(render(&state, "shop/producto.html", contexto)?.into_response())
}

// ---------------------------------------------------------------------------
// Carrito
// ---------------------------------------------------------------------------

pub async fn carrito_get(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = usuario_actual(&state, &session).await?;
    let (items, total) = items_carrito(&state, &session).await?;
    let base = base(&state, &session, usuario.as_ref()).await?;
    let contexto = combinar(base, serde_json::json!({ "items": items, "total": total }));
    Ok(render(&state, "shop/carrito.html", contexto)?.into_response())
}

pub async fn carrito_agregar(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<AgregarForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let cantidad = form.cantidad.unwrap_or(1).clamp(1, cart::MAX_CANTIDAD);
    let fila = sqlx::query("SELECT id, nombre, stock FROM productos WHERE id = ? AND activo = 1")
        .bind(form.producto_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let stock: i64 = fila.get("stock");
    let nombre: String = fila.get("nombre");
    if stock <= 0 {
        flash(&session, "warning", "Ese producto está agotado.").await?;
        return Ok(Redirect::to(&format!("/producto/{}", form.producto_id)).into_response());
    }

    let mut actual = cart::leer(&session).await?;
    let nueva = (actual.get(&form.producto_id).copied().unwrap_or(0) + cantidad)
        .min(cart::MAX_CANTIDAD)
        .min(stock);
    actual.insert(form.producto_id, nueva);
    cart::guardar(&session, &actual).await?;
    flash(
        &session,
        "success",
        format!("Se agregó «{nombre}» al carrito."),
    )
    .await?;
    Ok(Redirect::to(&seguro_redirect(form.volver.as_deref(), "/carrito")).into_response())
}

pub async fn carrito_actualizar(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> AppResult<Response> {
    let token = form.get("csrf_token").cloned().unwrap_or_default();
    validar_csrf(&state, &session, &headers, &token).await?;
    let mut actual = cart::leer(&session).await?;

    for clave in form.keys() {
        if let Some(id) = clave.strip_prefix("quitar_") {
            if let Some(id) = entero_rango(id, 1, 2_000_000_000) {
                actual.remove(&id);
            }
        }
    }
    for (clave, valor) in form.iter() {
        let Some(id) = clave.strip_prefix("cantidad_") else {
            continue;
        };
        let Some(id) = entero_rango(id, 1, 2_000_000_000) else {
            continue;
        };
        let Some(cantidad) = entero_rango(valor, 0, cart::MAX_CANTIDAD) else {
            continue;
        };
        if cantidad == 0 {
            actual.remove(&id);
        } else {
            let stock: Option<i64> =
                sqlx::query("SELECT stock FROM productos WHERE id = ? AND activo = 1")
                    .bind(id)
                    .fetch_optional(&state.pool)
                    .await?
                    .map(|fila| fila.get("stock"));
            if let Some(stock) = stock {
                actual.insert(id, cantidad.min(stock).min(cart::MAX_CANTIDAD));
            }
        }
    }

    cart::guardar(&session, &actual).await?;
    flash(&session, "success", "Carrito actualizado.").await?;
    Ok(Redirect::to("/carrito").into_response())
}

pub async fn carrito_quitar(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(producto_id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let mut actual = cart::leer(&session).await?;
    actual.remove(&producto_id);
    cart::guardar(&session, &actual).await?;
    flash(&session, "success", "Producto retirado del carrito.").await?;
    Ok(Redirect::to("/carrito").into_response())
}

// ---------------------------------------------------------------------------
// Pedidos
// ---------------------------------------------------------------------------

fn generar_referencia() -> AppResult<String> {
    let bytes = bytes_aleatorios(4)?;
    let sufijo: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
    Ok(format!("NK-{}-{sufijo}", Utc::now().format("%Y")))
}

pub async fn checkout_get(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_usuario(&state, &session, "/checkout").await?;
    let (items, total) = items_carrito(&state, &session).await?;
    if items.is_empty() {
        flash(&session, "warning", "El carrito está vacío.").await?;
        return Ok(Redirect::to("/").into_response());
    }
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "items": items,
            "total": total,
            "direccion": "",
            "telefono": "",
            "notas": "",
        }),
    );
    Ok(render(&state, "shop/checkout.html", contexto)?.into_response())
}

pub async fn checkout_post(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<CheckoutForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, "/checkout").await?;
    let (items, total) = items_carrito(&state, &session).await?;
    if items.is_empty() {
        flash(&session, "warning", "El carrito está vacío.").await?;
        return Ok(Redirect::to("/").into_response());
    }

    let direccion = limpiar_texto(&form.direccion, 200, true);
    let telefono = limpiar_texto(&form.telefono, 25, false);
    let notas = limpiar_texto(form.notas.as_deref().unwrap_or(""), 300, true);
    let mut errores = Vec::new();
    if direccion.chars().count() < 10 {
        errores.push("Ingrese una dirección de envío completa (mínimo 10 caracteres).");
    }
    if !telefono_valido(&telefono) {
        errores.push("Ingrese un teléfono de contacto válido.");
    }
    if notas.chars().count() > 300 {
        errores.push("Las notas no pueden superar los 300 caracteres.");
    }
    if !errores.is_empty() {
        for error in errores {
            flash(&session, "error", error).await?;
        }
        let base = base(&state, &session, Some(&usuario)).await?;
        let contexto = combinar(
            base,
            serde_json::json!({
                "items": items,
                "total": total,
                "direccion": direccion,
                "telefono": telefono,
                "notas": notas,
            }),
        );
        let html = render(&state, "shop/checkout.html", contexto)?;
        return Ok((StatusCode::BAD_REQUEST, html).into_response());
    }

    let direccion_cifrada = cifrar(&direccion, "direccion_envio", &state.config.data_key)?;
    let telefono_cifrado = cifrar(&telefono, "telefono", &state.config.data_key)?;
    let carrito = cart::leer(&session).await?;

    let resultado: AppResult<(i64, String, i64)> = async {
        let mut tx = state.pool.begin().await?;
        let mut total_servidor = 0i64;
        let mut lineas: Vec<(i64, String, i64, i64)> = Vec::new();
        for (producto_id, cantidad) in &carrito {
            let fila = sqlx::query(
                "SELECT id, nombre, precio_centavos, stock, activo FROM productos WHERE id = ?",
            )
            .bind(producto_id)
            .fetch_optional(&mut *tx)
            .await?;
            let Some(fila) = fila else {
                return Err(AppError::BadRequest(
                    "Uno de los productos ya no está disponible.".into(),
                ));
            };
            let activo: i64 = fila.get("activo");
            let stock: i64 = fila.get("stock");
            let nombre: String = fila.get("nombre");
            let precio: i64 = fila.get("precio_centavos");
            if activo == 0 {
                return Err(AppError::BadRequest(
                    "Uno de los productos ya no está disponible.".into(),
                ));
            }
            if stock < *cantidad {
                return Err(AppError::BadRequest(format!(
                    "Stock insuficiente de «{nombre}»."
                )));
            }
            total_servidor += precio * cantidad;
            lineas.push((*producto_id, nombre, *cantidad, precio));
        }

        let referencia = generar_referencia()?;
        let insertado = sqlx::query(
            "INSERT INTO pedidos
                (referencia, usuario_id, total_centavos, direccion_envio_enc, telefono_enc, notas)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&referencia)
        .bind(usuario.id)
        .bind(total_servidor)
        .bind(&direccion_cifrada)
        .bind(&telefono_cifrado)
        .bind(&notas)
        .execute(&mut *tx)
        .await?;
        let pedido_id = insertado.last_insert_rowid();

        for (producto_id, nombre, cantidad, precio) in lineas {
            sqlx::query(
                "INSERT INTO pedido_items
                    (pedido_id, producto_id, cantidad, precio_unitario_centavos, nombre_producto)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(pedido_id)
            .bind(producto_id)
            .bind(cantidad)
            .bind(precio)
            .bind(nombre)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE productos SET stock = stock - ?, actualizado_en = ? WHERE id = ?")
                .bind(cantidad)
                .bind(crate::security::ahora_iso())
                .bind(producto_id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok((pedido_id, referencia, total_servidor))
    }
    .await;

    match resultado {
        Ok((pedido_id, referencia, total_servidor)) => {
            cart::guardar(&session, &BTreeMap::new()).await?;
            auditar(
                &state,
                Some(&usuario),
                None,
                "pedido_creado",
                "ok",
                Some("pedido"),
                Some(&pedido_id.to_string()),
                &format!("Referencia {referencia}; total {total_servidor} centavos"),
                &headers,
            )
            .await;
            flash(
                &session,
                "success",
                format!("Pedido {referencia} registrado correctamente."),
            )
            .await?;
            Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response())
        }
        Err(AppError::BadRequest(mensaje)) => {
            flash(&session, "error", mensaje).await?;
            Ok(Redirect::to("/carrito").into_response())
        }
        Err(error) => Err(error),
    }
}

pub async fn mis_pedidos(State(state): State<AppState>, session: Session) -> AppResult<Response> {
    let usuario = requerir_usuario(&state, &session, "/mis-pedidos").await?;
    let filas = sqlx::query(
        "SELECT p.id, p.referencia, p.estado, p.total_centavos, p.creado_en, u.email AS cliente_email
         FROM pedidos p JOIN usuarios u ON u.id = p.usuario_id
         WHERE p.usuario_id = ? ORDER BY p.creado_en DESC",
    )
    .bind(usuario.id)
    .fetch_all(&state.pool)
    .await?;
    let pedidos: Vec<PedidoResumen> = filas.iter().map(PedidoResumen::desde_fila).collect();
    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(base, serde_json::json!({ "pedidos": pedidos }));
    Ok(render(&state, "shop/mis_pedidos.html", contexto)?.into_response())
}

async fn pedido_completo(
    state: &AppState,
    referencia: &str,
) -> AppResult<(Pedido, Vec<ItemPedido>)> {
    let fila = sqlx::query(
        "SELECT p.*, u.email AS cliente_email, u.nombre AS cliente_nombre
         FROM pedidos p JOIN usuarios u ON u.id = p.usuario_id
         WHERE p.referencia = ?",
    )
    .bind(referencia)
    .fetch_optional(&state.pool)
    .await?;
    let Some(fila) = fila else {
        return Err(AppError::NotFound);
    };
    let pedido = Pedido::desde_fila(&fila);
    let items = sqlx::query(
        "SELECT producto_id, cantidad, precio_unitario_centavos, nombre_producto
         FROM pedido_items WHERE pedido_id = ? ORDER BY id",
    )
    .bind(pedido.id)
    .fetch_all(&state.pool)
    .await?
    .iter()
    .map(ItemPedido::desde_fila)
    .collect();
    Ok((pedido, items))
}

pub async fn pedido_detalle(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(referencia): Path<String>,
) -> AppResult<Response> {
    let usuario = requerir_usuario(&state, &session, &format!("/pedido/{referencia}")).await?;
    let (pedido, items) = pedido_completo(&state, &referencia).await?;
    let propietario = pedido.usuario_id == usuario.id;
    let staff = es_staff(&usuario);
    if !propietario && !staff {
        auditar(
            &state,
            Some(&usuario),
            None,
            "pedido_acceso_denegado",
            "denegado",
            Some("pedido"),
            Some(&pedido.id.to_string()),
            &format!("Intento sobre {referencia}"),
            &headers,
        )
        .await;
        return Err(AppError::Forbidden);
    }

    let direccion = descifrar(
        &pedido.direccion_envio_enc,
        "direccion_envio",
        &state.config.data_key,
    )
    .unwrap_or_else(|_| "[dato no disponible]".to_string());
    let telefono = descifrar(&pedido.telefono_enc, "telefono", &state.config.data_key)
        .unwrap_or_else(|_| "[dato no disponible]".to_string());

    let base = base(&state, &session, Some(&usuario)).await?;
    let contexto = combinar(
        base,
        serde_json::json!({
            "pedido": pedido,
            "items": items,
            "direccion": direccion,
            "telefono": telefono,
            "puede_cancelar": propietario && pedido.estado == "pendiente",
            "es_staff": staff,
            "transiciones": transiciones(&pedido.estado),
        }),
    );
    Ok(render(&state, "shop/pedido.html", contexto)?.into_response())
}

pub async fn pedido_cancelar(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(referencia): Path<String>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    validar_csrf(&state, &session, &headers, &form.csrf_token).await?;
    let usuario = requerir_usuario(&state, &session, &format!("/pedido/{referencia}")).await?;
    let (pedido, items) = pedido_completo(&state, &referencia).await?;
    if pedido.usuario_id != usuario.id {
        return Err(AppError::Forbidden);
    }
    if pedido.estado != "pendiente" {
        flash(
            &session,
            "warning",
            "Solo se pueden cancelar pedidos pendientes.",
        )
        .await?;
        return Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response());
    }

    let mut tx = state.pool.begin().await?;
    let estado: String = sqlx::query("SELECT estado FROM pedidos WHERE id = ?")
        .bind(pedido.id)
        .fetch_one(&mut *tx)
        .await?
        .get("estado");
    if estado != "pendiente" {
        tx.rollback().await.ok();
        flash(&session, "error", "El pedido ya no está pendiente.").await?;
        return Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response());
    }
    sqlx::query("UPDATE pedidos SET estado = 'cancelado', actualizado_en = ? WHERE id = ?")
        .bind(crate::security::ahora_iso())
        .bind(pedido.id)
        .execute(&mut *tx)
        .await?;
    for item in &items {
        sqlx::query("UPDATE productos SET stock = stock + ? WHERE id = ?")
            .bind(item.cantidad)
            .bind(item.producto_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    auditar(
        &state,
        Some(&usuario),
        None,
        "pedido_cancelado",
        "ok",
        Some("pedido"),
        Some(&pedido.id.to_string()),
        &format!("Cancelado por el cliente; referencia {referencia}"),
        &headers,
    )
    .await;
    flash(&session, "success", "Pedido cancelado y stock restituido.").await?;
    Ok(Redirect::to(&format!("/pedido/{referencia}")).into_response())
}

// Evita advertencia por el import usado solo en compilaciones con ciertos
// formularios dinámicos.
#[allow(dead_code)]
fn _tipos(_: Duration) {}
