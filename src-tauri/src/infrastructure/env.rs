//! Orígenes públicos validados al compilar. Cambiar .env requiere recompilar el cliente.
pub const API_BASE_URL: &str = env!("API_BASE_URL");
pub const FRONTEND_URL: &str = env!("FRONTEND_URL");
pub const API_PROXY_URL: &str = env!("API_PROXY_URL");

#[cfg(test)]
#[path = "../../env_config.rs"]
mod config_tests;
