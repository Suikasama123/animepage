pub const ROLES: &[&str] = &["cliente", "vendedor", "administrador", "auditor"];
pub const ESTADOS: &[&str] = &["pendiente", "pagado", "enviado", "entregado", "cancelado"];

pub fn transiciones(estado: &str) -> Vec<&'static str> {
    match estado {
        "pendiente" => vec!["pagado", "cancelado"],
        "pagado" => vec!["enviado", "cancelado"],
        "enviado" => vec!["entregado"],
        _ => Vec::new(),
    }
}

pub fn es_transicion_valida(actual: &str, nuevo: &str) -> bool {
    transiciones(actual).contains(&nuevo)
}
