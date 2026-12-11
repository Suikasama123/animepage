use axum::response::Html;
use minijinja::{value::Value, Environment};
use serde::Serialize;
use serde_json::{json, Map};
use tower_sessions::Session;

use crate::{
    error::AppResult,
    models::{Usuario, UsuarioVista},
    security::{estado_legible, formato_fecha, formato_precio, rol_legible},
    state::AppState,
};

pub fn crear_entorno() -> Environment<'static> {
    let mut env = Environment::new();
    env.set_loader(minijinja::path_loader("templates"));

    env.add_filter("precio", |valor: Value| {
        formato_precio(valor.as_i64().unwrap_or(0))
    });
    env.add_filter("fecha", |valor: Value| {
        formato_fecha(valor.as_str().unwrap_or(""))
    });
    env.add_filter("estado_legible", |valor: Value| {
        estado_legible(valor.as_str().unwrap_or("")).to_string()
    });
    env.add_filter("rol_legible", |valor: Value| {
        rol_legible(valor.as_str().unwrap_or("")).to_string()
    });
    env.add_filter("resumen", |valor: Value| {
        let texto = valor.as_str().unwrap_or("");
        let recortado: String = texto.chars().take(150).collect();
        if texto.chars().count() > 150 {
            format!("{recortado}…")
        } else {
            recortado
        }
    });
    env.add_filter(
        "si_no",
        |valor: Value| {
            if valor.is_true() {
                "Sí"
            } else {
                "No"
            }
        },
    );

    env
}

pub fn render(
    state: &AppState,
    plantilla: &str,
    contexto: impl Serialize,
) -> AppResult<Html<String>> {
    let template = state.env.get_template(plantilla)?;
    Ok(Html(template.render(contexto)?))
}

pub async fn base(
    _state: &AppState,
    session: &Session,
    usuario: Option<&Usuario>,
) -> AppResult<serde_json::Value> {
    let csrf = crate::security::csrf(session).await?;
    let mensajes = crate::security::tomar_flash(session).await;
    let carrito_cantidad = crate::cart::cantidad(session).await;
    let usuario_actual = usuario.map(UsuarioVista::from);

    Ok(json!({
        "csrf_token": csrf,
        "usuario_actual": usuario_actual,
        "mensajes": mensajes,
        "carrito_cantidad": carrito_cantidad,
        "anio": chrono::Utc::now().format("%Y").to_string(),
    }))
}

pub fn combinar(base: serde_json::Value, extra: serde_json::Value) -> serde_json::Value {
    let mut mapa = match base {
        serde_json::Value::Object(mapa) => mapa,
        _ => Map::new(),
    };
    if let serde_json::Value::Object(extra) = extra {
        for (clave, valor) in extra {
            mapa.insert(clave, valor);
        }
    }
    serde_json::Value::Object(mapa)
}
