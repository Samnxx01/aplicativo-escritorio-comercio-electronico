use super::models::Catalog;
pub trait RouteRepository {
    async fn check_portal(&self, url: &reqwest::Url) -> Result<(), &'static str>;
    async fn public_catalog(&self) -> Result<Catalog, &'static str>;
}
