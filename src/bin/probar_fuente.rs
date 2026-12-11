//! Utilidad de diagnóstico: resuelve un episodio sin pasar por el servidor web.

use nakama_store::anime_fuente::AnimeFuente;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "debug".into()),
        )
        .init();
    let fuente = AnimeFuente::nuevo().expect("cliente");
    // nosemgrep: rust.lang.security.args.args -- diagnóstico local, sin datos de red
    let args: Vec<String> = std::env::args().collect();
    let id = args.get(1).map(String::as_str).unwrap_or("pljkp");
    let titulo = args.get(2).map(String::as_str).unwrap_or("K-On!");
    let numero = args
        .get(3)
        .and_then(|valor| valor.parse().ok())
        .unwrap_or(1);
    match fuente.resolver(id, titulo, numero).await {
        Ok(urls) => {
            for url in urls {
                println!("URL: {url}");
            }
        }
        Err(error) => println!("ERROR: {error}"),
    }
}
