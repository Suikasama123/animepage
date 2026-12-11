use std::collections::BTreeMap;

use tower_sessions::Session;

use crate::{error::AppResult, security::entero_rango};

pub const MAX_CANTIDAD: i64 = 10;

/// Lee el carrito de la sesión saneando claves y cantidades.
pub async fn leer(session: &Session) -> AppResult<BTreeMap<i64, i64>> {
    let crudo = session
        .get::<BTreeMap<String, i64>>("carrito")
        .await
        .map_err(crate::error::AppError::interno)?
        .unwrap_or_default();
    let mut carrito = BTreeMap::new();
    for (clave, cantidad) in crudo {
        if let (Some(id), Some(cantidad)) = (
            entero_rango(&clave, 1, 2_000_000_000),
            (1..=MAX_CANTIDAD).contains(&cantidad).then_some(cantidad),
        ) {
            carrito.insert(id, cantidad);
        }
    }
    Ok(carrito)
}

pub async fn guardar(session: &Session, carrito: &BTreeMap<i64, i64>) -> AppResult<()> {
    let serializable: BTreeMap<String, i64> = carrito
        .iter()
        .map(|(id, cantidad)| (id.to_string(), *cantidad))
        .collect();
    session
        .insert("carrito", &serializable)
        .await
        .map_err(crate::error::AppError::interno)?;
    Ok(())
}

pub async fn cantidad(session: &Session) -> i64 {
    leer(session).await.map(|c| c.values().sum()).unwrap_or(0)
}
