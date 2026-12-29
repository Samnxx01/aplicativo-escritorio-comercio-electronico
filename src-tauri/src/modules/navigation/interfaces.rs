use super::models::Catalog;
pub trait RouteRepository {
    async fn public_catalog(&self) -> Result<Catalog, &'static str>;
}
