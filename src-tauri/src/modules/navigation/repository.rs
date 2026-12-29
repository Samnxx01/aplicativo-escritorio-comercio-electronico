use super::{interfaces::RouteRepository, models::Catalog};
use crate::infrastructure::http::ApiBase;

pub struct HttpRoutes(pub ApiBase);
impl RouteRepository for HttpRoutes {
    async fn public_catalog(&self) -> Result<Catalog, &'static str> {
        self.0
            .read(&["seguridad", "rutas", "listarRutas", "public"])
            .await
    }
}
