use super::models::{Spec, Table};
use serde_json::Value;
pub trait Repository {
    async fn get(&self, spec: &Spec, page: Option<u16>) -> Result<Value, &'static str>;
    async fn actions(&self, path: &str) -> Result<Value, &'static str>;
    fn store(&self, table: &Table) -> Result<(), &'static str>;
    fn cached(&self) -> Result<Table, &'static str>;
}
