-- =====================================================================
-- Nakama Store - esquema de base de datos SQLite
-- Todas las escrituras de la aplicación usan consultas parametrizadas.
-- =====================================================================
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS usuarios (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    email               TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    nombre              TEXT    NOT NULL,
    password_hash       TEXT    NOT NULL,
    rol                 TEXT    NOT NULL CHECK (rol IN ('cliente', 'vendedor', 'administrador', 'auditor')),
    activo              INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
    -- Secreto TOTP cifrado con AES-256-GCM (nunca en claro).
    totp_secret_enc     TEXT,
    totp_habilitado     INTEGER NOT NULL DEFAULT 0 CHECK (totp_habilitado IN (0, 1)),
    -- Último paso de 30 s aceptado: evita la reutilización (replay) de códigos.
    totp_ultimo_paso    INTEGER,
    intentos_fallidos   INTEGER NOT NULL DEFAULT 0,
    bloqueado_hasta     TEXT,
    -- Se incrementa al cambiar contraseña o desactivar la cuenta para
    -- invalidar las sesiones emitidas anteriormente.
    session_version     INTEGER NOT NULL DEFAULT 0,
    creado_en           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    actualizado_en      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_usuarios_rol ON usuarios(rol);

CREATE TABLE IF NOT EXISTS productos (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre              TEXT    NOT NULL,
    descripcion         TEXT    NOT NULL DEFAULT '',
    categoria           TEXT    NOT NULL,
    precio_centavos     INTEGER NOT NULL CHECK (precio_centavos >= 0),
    stock               INTEGER NOT NULL DEFAULT 0 CHECK (stock >= 0),
    imagen_url          TEXT    NOT NULL DEFAULT '',
    activo              INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
    creado_en           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    actualizado_en      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_productos_activo ON productos(activo, categoria);

CREATE TABLE IF NOT EXISTS pedidos (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    -- Referencia pública no secuencial: evita enumerar pedidos ajenos.
    referencia          TEXT    NOT NULL UNIQUE,
    usuario_id          INTEGER NOT NULL REFERENCES usuarios(id),
    estado              TEXT    NOT NULL DEFAULT 'pendiente'
                        CHECK (estado IN ('pendiente', 'pagado', 'enviado', 'entregado', 'cancelado')),
    total_centavos      INTEGER NOT NULL CHECK (total_centavos >= 0),
    direccion_envio_enc TEXT    NOT NULL,
    telefono_enc        TEXT    NOT NULL,
    notas               TEXT    NOT NULL DEFAULT '',
    creado_en           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    actualizado_en      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_pedidos_usuario ON pedidos(usuario_id, creado_en);
CREATE INDEX IF NOT EXISTS idx_pedidos_estado ON pedidos(estado);

CREATE TABLE IF NOT EXISTS pedido_items (
    id                       INTEGER PRIMARY KEY AUTOINCREMENT,
    pedido_id                INTEGER NOT NULL REFERENCES pedidos(id) ON DELETE CASCADE,
    producto_id              INTEGER NOT NULL REFERENCES productos(id),
    cantidad                 INTEGER NOT NULL CHECK (cantidad > 0),
    precio_unitario_centavos INTEGER NOT NULL CHECK (precio_unitario_centavos >= 0),
    -- Instantánea del nombre: el historial no cambia si el producto se edita.
    nombre_producto          TEXT    NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_items_pedido ON pedido_items(pedido_id);

CREATE TABLE IF NOT EXISTS auditoria (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    ts           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    actor_id     INTEGER,
    actor_email  TEXT    NOT NULL DEFAULT 'anonimo',
    accion       TEXT    NOT NULL,
    resultado    TEXT    NOT NULL CHECK (resultado IN ('ok', 'fallo', 'denegado')),
    entidad      TEXT,
    entidad_id   TEXT,
    ip           TEXT    NOT NULL DEFAULT '',
    user_agent   TEXT    NOT NULL DEFAULT '',
    detalle      TEXT    NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_auditoria_ts ON auditoria(ts);
CREATE INDEX IF NOT EXISTS idx_auditoria_accion ON auditoria(accion, ts);
CREATE INDEX IF NOT EXISTS idx_auditoria_actor ON auditoria(actor_email, ts);

-- =====================================================================
-- Cartelera de anime (metadatos y episodios)
-- =====================================================================
CREATE TABLE IF NOT EXISTS anime (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    mal_id          INTEGER UNIQUE,
    titulo          TEXT    NOT NULL,
    titulo_ingles   TEXT    NOT NULL DEFAULT '',
    sinopsis        TEXT    NOT NULL DEFAULT '',
    generos         TEXT    NOT NULL DEFAULT '',
    tipo            TEXT    NOT NULL DEFAULT 'TV',
    episodios       INTEGER NOT NULL DEFAULT 0 CHECK (episodios >= 0),
    estado          TEXT    NOT NULL DEFAULT 'Finalizado'
                    CHECK (estado IN ('En emisión', 'Finalizado', 'Próximamente')),
    dia_emision     TEXT    NOT NULL DEFAULT '',
    temporada       TEXT    NOT NULL DEFAULT '',
    anio            INTEGER NOT NULL DEFAULT 2026,
    puntuacion      REAL    NOT NULL DEFAULT 0,
    estudio         TEXT    NOT NULL DEFAULT '',
    imagen_url      TEXT    NOT NULL DEFAULT '/static/img/anime/placeholder.svg',
    trailer_url     TEXT    NOT NULL DEFAULT '',
    fuente_id       TEXT    NOT NULL DEFAULT '',
    destacado       INTEGER NOT NULL DEFAULT 0 CHECK (destacado IN (0, 1)),
    activo          INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
    creado_en       TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    actualizado_en  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX IF NOT EXISTS idx_anime_estado ON anime(activo, estado, dia_emision);
CREATE INDEX IF NOT EXISTS idx_anime_destacado ON anime(destacado, activo);

CREATE TABLE IF NOT EXISTS episodios (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    anime_id      INTEGER NOT NULL REFERENCES anime(id) ON DELETE CASCADE,
    numero        INTEGER NOT NULL CHECK (numero > 0),
    titulo        TEXT    NOT NULL DEFAULT '',
    duracion_min  INTEGER NOT NULL DEFAULT 24,
    video_url     TEXT    NOT NULL DEFAULT '',
    es_demo       INTEGER NOT NULL DEFAULT 0 CHECK (es_demo IN (0, 1)),
    UNIQUE (anime_id, numero)
);

CREATE INDEX IF NOT EXISTS idx_episodios_anime ON episodios(anime_id, numero);

CREATE TABLE IF NOT EXISTS mi_lista (
    usuario_id    INTEGER NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE,
    anime_id      INTEGER NOT NULL REFERENCES anime(id) ON DELETE CASCADE,
    estado        TEXT    NOT NULL DEFAULT 'viendo'
                  CHECK (estado IN ('viendo', 'pendiente', 'completado', 'abandonado')),
    progreso      INTEGER NOT NULL DEFAULT 0 CHECK (progreso >= 0),
    actualizado_en TEXT   NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    PRIMARY KEY (usuario_id, anime_id)
);

CREATE INDEX IF NOT EXISTS idx_mi_lista_usuario ON mi_lista(usuario_id, actualizado_en);
