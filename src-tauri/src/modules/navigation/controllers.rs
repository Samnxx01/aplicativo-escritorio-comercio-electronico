use super::{models::Link, repository::HttpRoutes, services};
#[tauri::command]
pub async fn public_routes() -> Result<Vec<Link>, &'static str> {
    services::load(HttpRoutes).await
}
