//! Prueba el catálogo y el primer fragmento, sin imprimir enlaces temporales.
use aniverse::anime_fuente::AnimeFuente;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let fuente = AnimeFuente::nuevo()?;
    let series = fuente.buscar("K-On!").await?;
    println!("{} títulos", series.len());
    let serie = series
        .iter()
        .find(|s| s.mal == Some(5680))
        .ok_or("Serie no encontrada")?;
    println!("{} episodios", fuente.episodios(&serie.id).await?.len());
    let lista = fuente.resolver(&serie.id, "1", false).await?;
    let ruta = lista
        .lines()
        .find(|s| s.starts_with("/media/"))
        .ok_or("Sin segmentos")?;
    let (clave, indice) = ruta[7..].split_once('/').ok_or("Ruta inválida")?;
    let r = fuente.recurso(clave, indice.parse()?).await?;
    println!(
        "{} segmentos; primer fragmento: {} bytes",
        lista.matches("#EXTINF:").count(),
        r.bytes().await?.len()
    );
    Ok(())
}
