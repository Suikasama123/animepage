//! Siembra la base de datos con cuentas de demostración y un catálogo base.
//!
//! Uso: `cargo run --bin seed`
//!
//! Las contraseñas y secretos TOTP se generan al azar y se imprimen una sola
//! vez. También se escriben en `instance/credenciales-demo.txt` con permisos
//! restringidos. Ese archivo está excluido del repositorio.

use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use nakama_store::config::Config;
use nakama_store::crypto::{bytes_aleatorios, cifrar};
use nakama_store::security::{ahora_iso, hash_password, normalizar_email};
use nakama_store::totp;
use sqlx::Row;

struct Cuenta {
    email: &'static str,
    nombre: &'static str,
    rol: &'static str,
}

const CUENTAS: &[Cuenta] = &[
    Cuenta {
        email: "admin@nakamastore.example",
        nombre: "Aiko Tanaka",
        rol: "administrador",
    },
    Cuenta {
        email: "vendedor@nakamastore.example",
        nombre: "Renzo Silva",
        rol: "vendedor",
    },
    Cuenta {
        email: "auditor@nakamastore.example",
        nombre: "María Fernández",
        rol: "auditor",
    },
    Cuenta {
        email: "cliente@nakamastore.example",
        nombre: "Diego Torres",
        rol: "cliente",
    },
];

struct Producto {
    nombre: &'static str,
    descripcion: &'static str,
    categoria: &'static str,
    precio: i64,
    stock: i64,
    imagen: &'static str,
}

const PRODUCTOS: &[Producto] = &[
    Producto {
        nombre: "Figura Kitsune de resina",
        descripcion: "Figura de edición limitada de 24 cm, pintada a mano, con base de madera y máscara kitsune intercambiable.",
        categoria: "Figuras",
        precio: 3490,
        stock: 8,
        imagen: "/static/img/figura-kitsune.svg",
    },
    Producto {
        nombre: "Manga Shonen Vol. 1",
        descripcion: "Primer tomo de la saga, edición oficial en español con sobrecubierta y páginas a color.",
        categoria: "Manga",
        precio: 650,
        stock: 25,
        imagen: "/static/img/manga-vol1.svg",
    },
    Producto {
        nombre: "Hoodie Nakama edición neón",
        descripcion: "Polera con capucha de algodón pesado, estampado reflectante y bolsillo canguro. Tallas M y L.",
        categoria: "Ropa",
        precio: 2490,
        stock: 14,
        imagen: "/static/img/hoodie-nakama.svg",
    },
    Producto {
        nombre: "Réplica de katana decorativa",
        descripcion: "Réplica de exhibición de 100 cm en acero inoxidable sin filo, soporte de pared incluido. Uso decorativo.",
        categoria: "Coleccionables",
        precio: 4590,
        stock: 5,
        imagen: "/static/img/katana-replica.svg",
    },
    Producto {
        nombre: "Póster neón A2",
        descripcion: "Impresión fine art de 420 × 594 mm en papel mate de 250 g, con acabado fluorescente.",
        categoria: "Pósteres",
        precio: 890,
        stock: 20,
        imagen: "/static/img/poster-neon.svg",
    },
    Producto {
        nombre: "Llavero del bosque",
        descripcion: "Llavero metálico esmaltado inspirado en el guardián del bosque. Incluye caja de regalo.",
        categoria: "Accesorios",
        precio: 320,
        stock: 40,
        imagen: "/static/img/llavero-totoro.svg",
    },
    Producto {
        nombre: "Cuaderno Sakura A5",
        descripcion: "Cuaderno cosido de 160 páginas punteadas, tapa dura con relieve floral y cinta separadora.",
        categoria: "Papelería",
        precio: 550,
        stock: 30,
        imagen: "/static/img/cuaderno-sakura.svg",
    },
    Producto {
        nombre: "Taza Oni térmica",
        descripcion: "Taza de cerámica de 350 ml con tapa y diseño oni. Apta para microondas y lavavajillas.",
        categoria: "Hogar",
        precio: 790,
        stock: 18,
        imagen: "/static/img/taza-oni.svg",
    },
];

struct AnimeSemilla {
    mal_id: i64,
    titulo: &'static str,
    titulo_ingles: &'static str,
    sinopsis: &'static str,
    generos: &'static str,
    tipo: &'static str,
    episodios: i64,
    estado: &'static str,
    dia_emision: &'static str,
    temporada: &'static str,
    anio: i64,
    puntuacion: f64,
    estudio: &'static str,
    imagen: &'static str,
    fuente_id: &'static str,
    destacado: i64,
}

const ANIMES: &[AnimeSemilla] = &[
    AnimeSemilla {
        mal_id: 5680,
        titulo: "K-On!",
        titulo_ingles: "K-On!",
        sinopsis: "Yui Hirasawa entra al club de música ligera de su escuela y, junto a cuatro compañeras, forma una banda que aprende a tocar, ensayar y disfrutar el último año de secundaria.",
        generos: "Comedia, Música, Recuentos de la vida",
        tipo: "TV",
        episodios: 13,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Primavera 2009",
        anio: 2009,
        puntuacion: 8.0,
        estudio: "Kyoto Animation",
        imagen: "/static/img/anime/k-on.svg",
        fuente_id: "pljkp",
        destacado: 1,
    },
    AnimeSemilla {
        mal_id: 7791,
        titulo: "K-On!!",
        titulo_ingles: "K-On!! Season 2",
        sinopsis: "La banda del club de música ligera regresa para su segundo año: nuevos conciertos, exámenes, festivales escolares y la promesa de seguir tocando juntas.",
        generos: "Comedia, Música, Recuentos de la vida",
        tipo: "TV",
        episodios: 26,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Primavera 2010",
        anio: 2010,
        puntuacion: 8.2,
        estudio: "Kyoto Animation",
        imagen: "/static/img/anime/k-on-2.svg",
        fuente_id: "1ijbu",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 52991,
        titulo: "Frieren",
        titulo_ingles: "Sousou no Frieren",
        sinopsis: "Tras derrotar al Rey Demonio, la maga elfa Frieren recorre el continente y descubre que los años humanos son demasiado cortos para entenderlos.",
        generos: "Fantasía, Aventura, Drama",
        tipo: "TV",
        episodios: 28,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Otoño 2023",
        anio: 2023,
        puntuacion: 9.3,
        estudio: "Madhouse",
        imagen: "/static/img/anime/frieren.svg",
        fuente_id: "ak2gr",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 40748,
        titulo: "Jujutsu Kaisen",
        titulo_ingles: "Jujutsu Kaisen",
        sinopsis: "Yuji Itadori ingiere un dedo maldito y entra en una escuela de hechicería donde estudiantes y maestros combaten espíritus nacidos del miedo humano.",
        generos: "Acción, Sobrenatural, Fantasía",
        tipo: "TV",
        episodios: 24,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Otoño 2020",
        anio: 2020,
        puntuacion: 8.6,
        estudio: "MAPPA",
        imagen: "/static/img/anime/jujutsu-kaisen.svg",
        fuente_id: "62reo",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 38000,
        titulo: "Demon Slayer",
        titulo_ingles: "Kimetsu no Yaiba",
        sinopsis: "Tanjiro Kamado se une a los cazadores de demonios para encontrar una cura para su hermana y vengar a su familia, entrenando bajo el aliento del agua y el sol.",
        generos: "Acción, Sobrenatural, Histórico",
        tipo: "TV",
        episodios: 26,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Primavera 2019",
        anio: 2019,
        puntuacion: 8.5,
        estudio: "ufotable",
        imagen: "/static/img/anime/demon-slayer.svg",
        fuente_id: "1smbn",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 16498,
        titulo: "Attack on Titan",
        titulo_ingles: "Shingeki no Kyojin",
        sinopsis: "La humanidad sobrevive tras murallas gigantes mientras titanes devoran a los humanos. Eren Yeager se alista para descubrir la verdad detrás de su mundo.",
        generos: "Acción, Drama, Fantasía oscura",
        tipo: "TV",
        episodios: 25,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Primavera 2013",
        anio: 2013,
        puntuacion: 9.0,
        estudio: "WIT Studio",
        imagen: "/static/img/anime/attack-on-titan.svg",
        fuente_id: "odsey",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 44511,
        titulo: "Chainsaw Man",
        titulo_ingles: "Chainsaw Man",
        sinopsis: "Denji sobrevive como cazador de demonios endeudado hasta fusionarse con su motosierra demoníaca y entrar a la Seguridad Pública con un sueño muy simple.",
        generos: "Acción, Sobrenatural, Comedia negra",
        tipo: "TV",
        episodios: 12,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Otoño 2022",
        anio: 2022,
        puntuacion: 8.5,
        estudio: "MAPPA",
        imagen: "/static/img/anime/chainsaw-man.svg",
        fuente_id: "s62rg",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 50265,
        titulo: "SPY x FAMILY",
        titulo_ingles: "SPY×FAMILY",
        sinopsis: "Un espía, una asesina y una niña telépata forman una familia falsa para cumplir una misión, mientras cada uno oculta su identidad a los demás.",
        generos: "Comedia, Acción, Espionaje",
        tipo: "TV",
        episodios: 25,
        estado: "En emisión",
        dia_emision: "Sábado",
        temporada: "Primavera 2022",
        anio: 2022,
        puntuacion: 8.5,
        estudio: "WIT Studio / CloverWorks",
        imagen: "/static/img/anime/spy-x-family.svg",
        fuente_id: "yyfp6",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 21,
        titulo: "One Piece",
        titulo_ingles: "One Piece",
        sinopsis: "Monkey D. Luffy y su tripulación recorren el Grand Line en busca del legendario One Piece, enfrentando marinos, piratas rivales y secretos del siglo vacío.",
        generos: "Aventura, Acción, Comedia",
        tipo: "TV",
        episodios: 278,
        estado: "En emisión",
        dia_emision: "Domingo",
        temporada: "En emisión",
        anio: 1999,
        puntuacion: 8.7,
        estudio: "Toei Animation",
        imagen: "/static/img/anime/one-piece.svg",
        fuente_id: "1ht8d",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 52299,
        titulo: "Solo Leveling",
        titulo_ingles: "Ore dake Level Up na Ken",
        sinopsis: "Sung Jinwoo, el cazador más débil, recibe un sistema que le permite subir de nivel sin límite y convertirse en la sombra más fuerte de la humanidad.",
        generos: "Acción, Fantasía, Aventura",
        tipo: "TV",
        episodios: 12,
        estado: "En emisión",
        dia_emision: "Sábado",
        temporada: "Invierno 2024",
        anio: 2024,
        puntuacion: 8.2,
        estudio: "A-1 Pictures",
        imagen: "/static/img/anime/solo-leveling.svg",
        fuente_id: "hnqk1",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 57334,
        titulo: "Dandadan",
        titulo_ingles: "Dandadan",
        sinopsis: "Una chica que cree en fantasmas y un chico obsesionado con los ovnis se enfrentan a lo paranormal cuando sus creencias resultan ser demasiado reales.",
        generos: "Acción, Comedia, Sobrenatural",
        tipo: "TV",
        episodios: 12,
        estado: "En emisión",
        dia_emision: "Jueves",
        temporada: "Otoño 2024",
        anio: 2024,
        puntuacion: 8.6,
        estudio: "Science SARU",
        imagen: "/static/img/anime/dandadan.svg",
        fuente_id: "j2np5",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 31964,
        titulo: "My Hero Academia",
        titulo_ingles: "Boku no Hero Academia",
        sinopsis: "Izuku Midoriya nace sin poderes en un mundo de superhéroes, pero hereda el don del héroe número uno y entra en la academia U.A. para demostrar su valor.",
        generos: "Acción, Superhéroes, Escolar",
        tipo: "TV",
        episodios: 13,
        estado: "Finalizado",
        dia_emision: "",
        temporada: "Primavera 2016",
        anio: 2016,
        puntuacion: 8.2,
        estudio: "Bones",
        imagen: "/static/img/anime/my-hero-academia.svg",
        fuente_id: "qqhbk",
        destacado: 0,
    },
    AnimeSemilla {
        mal_id: 60011,
        titulo: "The One Piece",
        titulo_ingles: "The One Piece",
        sinopsis: "Remake del viaje de Luffy desde el sombrero de paja hasta el Grand Line, con animación nueva y una mirada renovada a la tripulación.",
        generos: "Aventura, Acción, Fantasía",
        tipo: "TV",
        episodios: 0,
        estado: "Próximamente",
        dia_emision: "Domingo",
        temporada: "Próximamente",
        anio: 2026,
        puntuacion: 0.0,
        estudio: "WIT Studio",
        imagen: "/static/img/anime/the-one-piece.svg",
        fuente_id: "",
        destacado: 0,
    },
];

fn password_aleatoria() -> String {
    let sufijo = URL_SAFE_NO_PAD.encode(bytes_aleatorios(12).expect("entropía"));
    format!("Nk-{sufijo}-Aa9!")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::desde_entorno()?;
    let estado = nakama_store::inicializar_estado(config).await?;
    let pool = &estado.pool;

    let total_usuarios: i64 = sqlx::query("SELECT COUNT(*) AS n FROM usuarios")
        .fetch_one(pool)
        .await?
        .get("n");
    if total_usuarios > 0 {
        println!("La base ya contiene usuarios ({total_usuarios}).");
        println!("Para una siembra limpia detenga la aplicación y elimine instance/nakama.db*");
        println!("(o ejecute: cargo run --bin seed -- --reset).");
    }

    // nosemgrep: rust.lang.security.args.args -- bandera de herramienta local de siembra
    let reset = std::env::args().any(|arg| arg == "--reset");
    if reset {
        println!("Eliminando datos de demostración…");
        sqlx::query("DELETE FROM auditoria").execute(pool).await?;
        sqlx::query("DELETE FROM mi_lista").execute(pool).await?;
        sqlx::query("DELETE FROM episodios").execute(pool).await?;
        sqlx::query("DELETE FROM anime").execute(pool).await?;
        sqlx::query("DELETE FROM pedido_items")
            .execute(pool)
            .await?;
        sqlx::query("DELETE FROM pedidos").execute(pool).await?;
        sqlx::query("DELETE FROM productos").execute(pool).await?;
        sqlx::query("DELETE FROM usuarios").execute(pool).await?;
        sqlx::query("DELETE FROM sqlite_sequence WHERE name IN ('usuarios','productos','pedidos','pedido_items','auditoria','anime','episodios')")
            .execute(pool)
            .await?;
    }

    let mut credenciales = String::new();
    credenciales.push_str("Nakama Store · credenciales de demostración\n");
    credenciales.push_str(&format!("Generado: {}\n", Utc::now().to_rfc3339()));
    credenciales.push_str("Elimine este archivo antes de publicar el repositorio.\n\n");

    println!("\n=== Cuentas de demostración ===");
    for cuenta in CUENTAS {
        let email = normalizar_email(cuenta.email);
        let existente = sqlx::query("SELECT id FROM usuarios WHERE email = ?")
            .bind(&email)
            .fetch_optional(pool)
            .await?;
        if existente.is_some() {
            println!("- {email}: ya existía, se conserva su contraseña actual.");
            continue;
        }

        let password = password_aleatoria();
        let hash = hash_password(&password).await?;
        let secreto = totp::generar_secreto();
        let secreto_cifrado = cifrar(&secreto, "totp_secret", &estado.config.totp_key)?;

        let id = sqlx::query(
            "INSERT INTO usuarios
                (email, nombre, password_hash, rol, totp_secret_enc, totp_habilitado)
             VALUES (?, ?, ?, ?, ?, 1)",
        )
        .bind(&email)
        .bind(cuenta.nombre)
        .bind(&hash)
        .bind(cuenta.rol)
        .bind(&secreto_cifrado)
        .execute(pool)
        .await?
        .last_insert_rowid();

        let uri = totp::uri(&secreto, &email);
        println!("\n[{rol}] {email}", rol = cuenta.rol);
        println!("  Contraseña: {password}");
        println!("  Secreto TOTP: {secreto}");
        println!("  Alta en app: {uri}");
        println!(
            "  Código actual: {}",
            totp::codigo_en_paso(&secreto, totp::paso_actual()).unwrap_or_default()
        );

        credenciales.push_str(&format!(
            "Rol: {}\nCorreo: {}\nContraseña: {}\nSecreto TOTP: {}\nAlta: {}\n\n",
            cuenta.rol, email, password, secreto, uri
        ));
        let _ = id;
    }

    println!("\n=== Catálogo ===");
    for producto in PRODUCTOS {
        let existente = sqlx::query("SELECT id FROM productos WHERE nombre = ?")
            .bind(producto.nombre)
            .fetch_optional(pool)
            .await?;
        if existente.is_some() {
            println!("- {}: ya existía.", producto.nombre);
            continue;
        }
        sqlx::query(
            "INSERT INTO productos
                (nombre, descripcion, categoria, precio_centavos, stock, imagen_url)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(producto.nombre)
        .bind(producto.descripcion)
        .bind(producto.categoria)
        .bind(producto.precio)
        .bind(producto.stock)
        .bind(producto.imagen)
        .execute(pool)
        .await?;
        println!("- {} ({}): agregado.", producto.nombre, producto.categoria);
    }

    println!("\n=== Cartelera de anime ===");
    for semilla in ANIMES {
        let existente: Option<i64> = sqlx::query("SELECT id FROM anime WHERE mal_id = ?")
            .bind(semilla.mal_id)
            .fetch_optional(pool)
            .await?
            .map(|fila| fila.get("id"));

        let anime_id = if let Some(id) = existente {
            println!("- {}: ya existía.", semilla.titulo);
            id
        } else {
            let id = sqlx::query(
                "INSERT INTO anime
                    (mal_id, titulo, titulo_ingles, sinopsis, generos, tipo, episodios,
                     estado, dia_emision, temporada, anio, puntuacion, estudio, imagen_url,
                     fuente_id, destacado, activo)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1)",
            )
            .bind(semilla.mal_id)
            .bind(semilla.titulo)
            .bind(semilla.titulo_ingles)
            .bind(semilla.sinopsis)
            .bind(semilla.generos)
            .bind(semilla.tipo)
            .bind(semilla.episodios)
            .bind(semilla.estado)
            .bind(semilla.dia_emision)
            .bind(semilla.temporada)
            .bind(semilla.anio)
            .bind(semilla.puntuacion)
            .bind(semilla.estudio)
            .bind(semilla.imagen)
            .bind(semilla.fuente_id)
            .bind(semilla.destacado)
            .execute(pool)
            .await?
            .last_insert_rowid();
            println!("- {} ({}): agregado.", semilla.titulo, semilla.estado);
            id
        };

        let capitulos: i64 = sqlx::query("SELECT COUNT(*) AS n FROM episodios WHERE anime_id = ?")
            .bind(anime_id)
            .fetch_one(pool)
            .await?
            .get("n");
        if capitulos == 0 {
            for numero in 1..=semilla.episodios {
                sqlx::query(
                    "INSERT INTO episodios (anime_id, numero, titulo, duracion_min, video_url, es_demo)
                     VALUES (?, ?, ?, 24, '', 0)",
                )
                .bind(anime_id)
                .bind(numero)
                .bind(format!("Episodio {numero}"))
                .execute(pool)
                .await?;
            }
        }
    }

    // Pedido de ejemplo para el cliente, útil para la demostración.
    let cliente_id: Option<i64> = sqlx::query("SELECT id FROM usuarios WHERE email = ?")
        .bind("cliente@nakamastore.example")
        .fetch_optional(pool)
        .await?
        .map(|fila| fila.get("id"));
    if let Some(cliente_id) = cliente_id {
        let pedidos: i64 = sqlx::query("SELECT COUNT(*) AS n FROM pedidos WHERE usuario_id = ?")
            .bind(cliente_id)
            .fetch_one(pool)
            .await?
            .get("n");
        if pedidos == 0 {
            let productos = sqlx::query(
                "SELECT id, nombre, precio_centavos FROM productos ORDER BY id LIMIT 2",
            )
            .fetch_all(pool)
            .await?;
            if productos.len() == 2 {
                let direccion = cifrar(
                    "Av. Central 1234, Edificio Central piso 3, Ciudad",
                    "direccion_envio",
                    &estado.config.data_key,
                )?;
                let telefono = cifrar("+1 555 0100", "telefono", &estado.config.data_key)?;
                let total: i64 = productos
                    .iter()
                    .map(|fila| fila.get::<i64, _>("precio_centavos"))
                    .sum();
                let referencia = format!(
                    "NK-{}-{}",
                    Utc::now().format("%Y"),
                    URL_SAFE_NO_PAD.encode(bytes_aleatorios(4)?)
                );
                let mut tx = pool.begin().await?;
                let pedido_id = sqlx::query(
                    "INSERT INTO pedidos
                        (referencia, usuario_id, total_centavos, direccion_envio_enc, telefono_enc, notas)
                     VALUES (?, ?, ?, ?, ?, ?)",
                )
                .bind(&referencia)
                .bind(cliente_id)
                .bind(total)
                .bind(&direccion)
                .bind(&telefono)
                .bind("Entregar por la tarde; llamar antes de llegar.")
                .execute(&mut *tx)
                .await?
                .last_insert_rowid();
                for fila in &productos {
                    sqlx::query(
                        "INSERT INTO pedido_items
                            (pedido_id, producto_id, cantidad, precio_unitario_centavos, nombre_producto)
                         VALUES (?, ?, 1, ?, ?)",
                    )
                    .bind(pedido_id)
                    .bind(fila.get::<i64, _>("id"))
                    .bind(fila.get::<i64, _>("precio_centavos"))
                    .bind(fila.get::<String, _>("nombre"))
                    .execute(&mut *tx)
                    .await?;
                }
                tx.commit().await?;
                println!(
                    "\nPedido de ejemplo {referencia} creado para cliente@nakamastore.example."
                );
            }
        }
    }

    sqlx::query(
        "INSERT INTO auditoria (actor_email, accion, resultado, detalle)
         VALUES ('sistema', 'seed', 'ok', ?)",
    )
    .bind(format!("Siembra ejecutada el {}", ahora_iso()))
    .execute(pool)
    .await?;

    fs::create_dir_all("instance")?;
    let mut archivo = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open("instance/credenciales-demo.txt")?;
    archivo.write_all(credenciales.as_bytes())?;

    println!("\nCredenciales guardadas en instance/credenciales-demo.txt (permisos 600).");
    println!("Recuerde: no versione ese archivo ni comparta los secretos.");
    Ok(())
}
