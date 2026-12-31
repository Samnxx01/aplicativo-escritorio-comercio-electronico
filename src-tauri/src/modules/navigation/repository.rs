//! Adaptador HTTP del catálogo público y del portal.
use super::{interfaces::RouteRepository, models::Catalog};
use crate::infrastructure::http::ApiBase;

/// Utiliza la base de API validada por la infraestructura.
pub struct HttpRoutes(pub ApiBase);
impl RouteRepository for HttpRoutes {
    async fn check_portal(&self, url: &reqwest::Url) -> Result<(), &'static str> {
        crate::infrastructure::http::check_portal(url).await
    }
    async fn public_catalog(&self) -> Result<Catalog, &'static str> {
        self.0
            .read(&["seguridad", "rutas", "listarRutas", "public"])
            .await
    }
}
