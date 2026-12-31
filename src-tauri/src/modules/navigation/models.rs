//! Tipos del catálogo público y respuestas del diagnóstico de conexión.
use serde::{Deserialize, Serialize};

/// Conserva cada entrada como JSON para poder descartar filas inválidas por separado.
#[derive(Deserialize)]
pub struct Catalog {
    pub success: bool,
    pub data: Vec<serde_json::Value>,
}

/// Campos de la ruta que intervienen en el orden y la visibilidad.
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

/// Datos mínimos que necesita la navegación pública.
#[derive(Serialize, Debug)]
pub struct Link {
    pub name: String,
    pub path: String,
}

/// Resultado de una consulta del catálogo, sin datos de sesión.
#[derive(Serialize)]
pub struct ConnectionStatus {
    pub origin: String,
    pub visible: usize,
    pub elapsed_ms: u128,
}
