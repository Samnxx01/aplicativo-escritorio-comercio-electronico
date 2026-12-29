use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Catalog {
    pub success: bool,
    pub data: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub name: String,
    pub path: String,
    pub estado_ruta: bool,
    pub mostrar_en_navbar_publico: bool,
    pub mostrar_en_sidebar: Option<bool>,
    pub access_type_codes: Vec<String>,
    pub order: Option<i64>,
}

#[derive(Serialize, Debug)]
pub struct Link {
    pub name: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct ConnectionStatus {
    pub origin: String,
    pub visible: usize,
    pub elapsed_ms: u128,
}
