//! Contrato que permite sustituir el transporte de rutas en las pruebas.
use super::models::Catalog;
/// Operaciones de lectura necesarias para descubrir el inicio.
pub trait RouteRepository {
    /// Comprueba que el destino del portal esté disponible.
    async fn check_portal(&self, url: &reqwest::Url) -> Result<(), &'static str>;
    /// Obtiene el catálogo sin aplicar aún los filtros de navegación.
    async fn public_catalog(&self) -> Result<Catalog, &'static str>;
}
