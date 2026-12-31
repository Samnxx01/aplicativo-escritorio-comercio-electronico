//! Comandos del arranque local. El destino final se calcula en Rust.
use super::{models::Link, repository::HttpRoutes, services};
use crate::infrastructure::http::ApiBase;
/// Devuelve las rutas públicas visibles en el orden del catálogo.
#[tauri::command]
pub async fn public_routes() -> Result<Vec<Link>, &'static str> {
    services::load(HttpRoutes(ApiBase::cloud()?)).await
}

/// Resuelve y valida el inicio antes de cambiar la ubicación de la ventana.
#[tauri::command]
pub async fn open_home(window: tauri::WebviewWindow) -> Result<(), &'static str> {
    if window.label() != "main" || !services::local_page(&window.url().map_err(|_| "WINDOW")?) {
        return Err("FORBIDDEN");
    }
    let url = services::home_url(HttpRoutes(ApiBase::cloud()?)).await?;
    window.navigate(url).map_err(|_| "WINDOW")
}
/// Mide la lectura del catálogo y devuelve origen, cantidad de enlaces y tiempo en milisegundos.
#[tauri::command]
pub async fn connection_status() -> Result<super::models::ConnectionStatus, &'static str> {
    let api = ApiBase::cloud()?;
    let origin = api.origin();
    let start = std::time::Instant::now();
    let links = services::load(HttpRoutes(api)).await?;
    Ok(super::models::ConnectionStatus {
        origin,
        visible: links.len(),
        elapsed_ms: start.elapsed().as_millis(),
    })
}
