use super::{models::Link, repository::HttpRoutes, services};
use crate::infrastructure::http::ApiBase;
#[tauri::command]
pub async fn public_routes() -> Result<Vec<Link>, &'static str> {
    services::load(HttpRoutes(ApiBase::cloud()?)).await
}

#[tauri::command]
pub async fn open_home(window: tauri::WebviewWindow) -> Result<(), &'static str> {
    if window.label() != "main" || !services::local_page(&window.url().map_err(|_| "WINDOW")?) {
        return Err("FORBIDDEN");
    }
    let url = services::home_url(HttpRoutes(ApiBase::cloud()?)).await?;
    window.navigate(url).map_err(|_| "WINDOW")
}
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
