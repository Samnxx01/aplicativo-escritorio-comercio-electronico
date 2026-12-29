use super::{interfaces::RouteRepository, models::Catalog};
use reqwest::{Client, Url, redirect::Policy};
use std::time::Duration;

pub struct HttpRoutes;
impl RouteRepository for HttpRoutes {
    async fn public_catalog(&self) -> Result<Catalog, &'static str> {
        let base = std::env::var("MABS_API_BASE_URL").or_else(|_| {
            if cfg!(debug_assertions) {
                Ok("http://localhost:8080/api".to_owned())
            } else {
                Err("CONFIG")
            }
        })?;
        let mut url = Url::parse(&base).map_err(|_| "CONFIG")?;
        let local = cfg!(debug_assertions)
            && url.scheme() == "http"
            && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if (!local && url.scheme() != "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err("CONFIG");
        }
        url.path_segments_mut()
            .map_err(|_| "CONFIG")?
            .pop_if_empty()
            .extend(["seguridad", "rutas", "listarRutas", "public"]);
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .map_err(|_| "CONFIG")?;
        let mut response = client.get(url).send().await.map_err(|_| "NETWORK")?;
        if !response.status().is_success() {
            return Err("HTTP");
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| "NETWORK")? {
            if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
                return Err("CATALOG");
            }
            bytes.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&bytes).map_err(|_| "CATALOG")
    }
}
