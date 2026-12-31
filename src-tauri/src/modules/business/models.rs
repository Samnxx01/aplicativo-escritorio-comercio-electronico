use serde::{Deserialize, Serialize};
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

pub struct Spec {
    pub route: &'static str,
    pub columns: &'static [(&'static str, &'static str)],
}
