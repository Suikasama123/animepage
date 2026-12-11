use serde::Serialize;
use sqlx::{sqlite::SqliteRow, Row};

#[derive(Clone, Debug)]
pub struct Usuario {
    pub id: i64,
    pub email: String,
    pub nombre: String,
    pub password_hash: String,
    pub rol: String,
    pub activo: bool,
    pub totp_secret_enc: Option<String>,
    pub totp_habilitado: bool,
    pub totp_ultimo_paso: Option<i64>,
    pub intentos_fallidos: i64,
    pub bloqueado_hasta: Option<String>,
    pub session_version: i64,
    pub creado_en: String,
}

impl Usuario {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            email: fila.get("email"),
            nombre: fila.get("nombre"),
            password_hash: fila.get("password_hash"),
            rol: fila.get("rol"),
            activo: fila.get::<i64, _>("activo") != 0,
            totp_secret_enc: fila.get("totp_secret_enc"),
            totp_habilitado: fila.get::<i64, _>("totp_habilitado") != 0,
            totp_ultimo_paso: fila.get("totp_ultimo_paso"),
            intentos_fallidos: fila.get("intentos_fallidos"),
            bloqueado_hasta: fila.get("bloqueado_hasta"),
            session_version: fila.get("session_version"),
            creado_en: fila.get("creado_en"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct UsuarioVista {
    pub id: i64,
    pub email: String,
    pub nombre: String,
    pub rol: String,
    pub activo: bool,
    pub totp_habilitado: bool,
    pub bloqueado: bool,
    pub creado_en: String,
}

impl From<&Usuario> for UsuarioVista {
    fn from(usuario: &Usuario) -> Self {
        Self {
            id: usuario.id,
            email: usuario.email.clone(),
            nombre: usuario.nombre.clone(),
            rol: usuario.rol.clone(),
            activo: usuario.activo,
            totp_habilitado: usuario.totp_habilitado,
            bloqueado: usuario.bloqueado_hasta.is_some(),
            creado_en: usuario.creado_en.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Producto {
    pub id: i64,
    pub nombre: String,
    pub descripcion: String,
    pub categoria: String,
    pub precio_centavos: i64,
    pub stock: i64,
    pub imagen_url: String,
    pub activo: bool,
    pub creado_en: String,
    pub actualizado_en: String,
}

impl Producto {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            nombre: fila.get("nombre"),
            descripcion: fila.get("descripcion"),
            categoria: fila.get("categoria"),
            precio_centavos: fila.get("precio_centavos"),
            stock: fila.get("stock"),
            imagen_url: fila.get("imagen_url"),
            activo: fila.get::<i64, _>("activo") != 0,
            creado_en: fila.get("creado_en"),
            actualizado_en: fila.get("actualizado_en"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ProductoBreve {
    pub id: i64,
    pub nombre: String,
    pub precio_centavos: i64,
    pub stock: i64,
    pub imagen_url: String,
}

impl ProductoBreve {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            nombre: fila.get("nombre"),
            precio_centavos: fila.get("precio_centavos"),
            stock: fila.get("stock"),
            imagen_url: fila.get("imagen_url"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PedidoResumen {
    pub id: i64,
    pub referencia: String,
    pub estado: String,
    pub total_centavos: i64,
    pub creado_en: String,
    pub cliente_email: String,
}

impl PedidoResumen {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            referencia: fila.get("referencia"),
            estado: fila.get("estado"),
            total_centavos: fila.get("total_centavos"),
            creado_en: fila.get("creado_en"),
            cliente_email: fila.get("cliente_email"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Pedido {
    pub id: i64,
    pub referencia: String,
    pub usuario_id: i64,
    pub estado: String,
    pub total_centavos: i64,
    pub direccion_envio_enc: String,
    pub telefono_enc: String,
    pub notas: String,
    pub creado_en: String,
    pub actualizado_en: String,
    pub cliente_email: String,
    pub cliente_nombre: String,
}

impl Pedido {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            referencia: fila.get("referencia"),
            usuario_id: fila.get("usuario_id"),
            estado: fila.get("estado"),
            total_centavos: fila.get("total_centavos"),
            direccion_envio_enc: fila.get("direccion_envio_enc"),
            telefono_enc: fila.get("telefono_enc"),
            notas: fila.get("notas"),
            creado_en: fila.get("creado_en"),
            actualizado_en: fila.get("actualizado_en"),
            cliente_email: fila.get("cliente_email"),
            cliente_nombre: fila.get("cliente_nombre"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ItemPedido {
    pub producto_id: i64,
    pub cantidad: i64,
    pub precio_unitario_centavos: i64,
    pub nombre_producto: String,
}

impl ItemPedido {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            producto_id: fila.get("producto_id"),
            cantidad: fila.get("cantidad"),
            precio_unitario_centavos: fila.get("precio_unitario_centavos"),
            nombre_producto: fila.get("nombre_producto"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct EventoAuditoria {
    pub id: i64,
    pub ts: String,
    pub actor_email: String,
    pub accion: String,
    pub resultado: String,
    pub entidad: Option<String>,
    pub entidad_id: Option<String>,
    pub ip: String,
    pub detalle: String,
}

impl EventoAuditoria {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            ts: fila.get("ts"),
            actor_email: fila.get("actor_email"),
            accion: fila.get("accion"),
            resultado: fila.get("resultado"),
            entidad: fila.get("entidad"),
            entidad_id: fila.get("entidad_id"),
            ip: fila.get("ip"),
            detalle: fila.get("detalle"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Anime {
    pub id: i64,
    pub mal_id: Option<i64>,
    pub titulo: String,
    pub titulo_ingles: String,
    pub sinopsis: String,
    pub generos: String,
    pub tipo: String,
    pub episodios: i64,
    pub estado: String,
    pub dia_emision: String,
    pub temporada: String,
    pub anio: i64,
    pub puntuacion: f64,
    pub estudio: String,
    pub imagen_url: String,
    pub trailer_url: String,
    pub fuente_id: String,
    pub destacado: bool,
    pub activo: bool,
}

impl Anime {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            mal_id: fila.get("mal_id"),
            titulo: fila.get("titulo"),
            titulo_ingles: fila.get("titulo_ingles"),
            sinopsis: fila.get("sinopsis"),
            generos: fila.get("generos"),
            tipo: fila.get("tipo"),
            episodios: fila.get("episodios"),
            estado: fila.get("estado"),
            dia_emision: fila.get("dia_emision"),
            temporada: fila.get("temporada"),
            anio: fila.get("anio"),
            puntuacion: fila.get("puntuacion"),
            estudio: fila.get("estudio"),
            imagen_url: fila.get("imagen_url"),
            trailer_url: fila.get("trailer_url"),
            fuente_id: fila.get("fuente_id"),
            destacado: fila.get::<i64, _>("destacado") != 0,
            activo: fila.get::<i64, _>("activo") != 0,
        }
    }

    pub fn generos_lista(&self) -> Vec<&str> {
        self.generos
            .split(',')
            .map(str::trim)
            .filter(|genero| !genero.is_empty())
            .collect()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Episodio {
    pub id: i64,
    pub anime_id: i64,
    pub numero: i64,
    pub titulo: String,
    pub duracion_min: i64,
    pub video_url: String,
    pub es_demo: bool,
}

impl Episodio {
    pub fn desde_fila(fila: &SqliteRow) -> Self {
        Self {
            id: fila.get("id"),
            anime_id: fila.get("anime_id"),
            numero: fila.get("numero"),
            titulo: fila.get("titulo"),
            duracion_min: fila.get("duracion_min"),
            video_url: fila.get("video_url"),
            es_demo: fila.get::<i64, _>("es_demo") != 0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct EntradaLista {
    pub anime: Anime,
    pub estado: String,
    pub progreso: i64,
    pub actualizado_en: String,
}
