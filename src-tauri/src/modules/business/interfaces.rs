//! Abstracción del backend y de la copia pública para probar permisos sin acceder a QA.
use super::models::{Spec, Table};
use serde_json::Value;
/// Las implementaciones reciben especificaciones de Rust y devuelven respuestas pendientes de validación.
pub trait Repository {
    /// Solicita un recurso con página opcional. La numeración comienza en uno.
    async fn get(&self, spec: &Spec, page: Option<u16>) -> Result<Value, &'static str>;
    /// Consulta los métodos permitidos para una sola ruta con la sesión vigente.
    async fn actions(&self, path: &str) -> Result<Value, &'static str>;
    /// Sustituye la copia del catálogo público del origen activo.
    fn store(&self, table: &Table) -> Result<(), &'static str>;
    /// Recupera la última copia pública o devuelve EMPTY si aún no existe.
    fn cached(&self) -> Result<Table, &'static str>;
}
