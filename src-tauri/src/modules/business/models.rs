//! Contrato de datos entre los servicios Rust y la interfaz de consultas.
use serde::{Deserialize, Serialize};
/// Lista cerrada de consultas aceptadas por IPC. Sus identificadores coinciden con las claves de components.json.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Module {
    Products,
    Users,
    Inventory,
    Kardex,
    Warehouses,
    Purchases,
    Sales,
    Pos,
    Cash,
    Clients,
    Suppliers,
    Accounting,
    Dian,
    Reports,
}

/// Lote proyectado. timestamp se expresa en segundos Unix. more indica otra página y truncated indica un recorte local.
#[derive(Serialize, Deserialize, Debug)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub timestamp: u64,
    pub cached: bool,
    pub truncated: bool,
    #[serde(default)]
    pub more: bool,
}

/// Ruta fija y pares de título visible y campo JSON. El orden también determina los índices usados por la interfaz.
pub struct Spec {
    pub route: &'static str,
    pub columns: &'static [(&'static str, &'static str)],
}
