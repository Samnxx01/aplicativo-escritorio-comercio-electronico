//! Transporte HTTPS. Las peticiones se construyen desde destinos configurados y segmentos controlados.
use super::env::{API_BASE_URL, API_PROXY_URL};
use reqwest::{Client, Url, redirect::Policy};
use serde::de::DeserializeOwned;
use std::{sync::OnceLock, time::Duration};

/// Origen y prefijo de API validados antes de construir una petición.
#[derive(Clone, Debug, PartialEq)]
pub struct ApiBase(Url);

impl ApiBase {
    /// Selecciona la API del mismo origen que el portal para la sesión web.
    pub fn qa_proxy() -> Result<Self, &'static str> {
        Self::parse(API_PROXY_URL)
    }
    /// Selecciona la API directa configurada durante la compilación.
    pub fn cloud() -> Result<Self, &'static str> {
        Self::parse(API_BASE_URL)
    }
    /// Limita la base a los dos valores aprobados por build.rs. Devuelve CONFIG si la URL no coincide.
    fn parse(base: &str) -> Result<Self, &'static str> {
        if !matches!(base, API_BASE_URL | API_PROXY_URL) {
            return Err("CONFIG");
        }
        Url::parse(base).map(Self).map_err(|_| "CONFIG")
    }

    /// Devuelve esquema y autoridad para el diagnóstico, sin ruta de consulta.
    pub fn origin(&self) -> String {
        self.0.origin().ascii_serialization()
    }

    /// Añade segmentos al prefijo de API y rechaza separadores o saltos de directorio.
    pub(crate) fn endpoint(&self, segments: &[&str]) -> Result<Url, &'static str> {
        let mut url = self.0.clone();
        if segments
            .iter()
            .any(|s| matches!(*s, "" | "." | "..") || s.contains(['/', '\\']))
        {
            return Err("CONFIG");
        }
        url.path_segments_mut()
            .map_err(|_| "CONFIG")?
            .pop_if_empty()
            .extend(segments);
        Ok(url)
    }

    /// Obtiene JSON público sin adjuntar credenciales.
    pub async fn read<T: DeserializeOwned>(&self, segments: &[&str]) -> Result<T, &'static str> {
        self.read_request(self.endpoint(segments)?, None).await
    }

    /// Lee JSON del mismo origen con una cookie opcional. Limita el cuerpo a 4 MiB.
    /// En consultas privadas distingue sesión inválida (401) de acceso denegado (403).
    pub(crate) async fn read_request<T: DeserializeOwned>(
        &self,
        url: Url,
        session: Option<reqwest::header::HeaderValue>,
    ) -> Result<T, &'static str> {
        if url.origin() != self.0.origin() {
            return Err("CONFIG");
        }
        let mut request = client()?.get(url);
        let private = session.is_some();
        if let Some(cookie) = session {
            request = request
                .header(reqwest::header::COOKIE, cookie)
                .header("x-auth-mode", "cookie");
        }
        let mut response = request.send().await.map_err(|_| "NETWORK")?;
        if private {
            match response.status().as_u16() {
                401 => return Err("SESSION"),
                403 => return Err("DENIED"),
                _ => {}
            }
        }
        check_status(&response)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_cloud_origins() {
        for url in [
            "https://example.org",
            "http://192.168.1.2",
            "https://127.0.0.1",
            "https://169.254.169.254",
            "https://user@10.0.0.1",
            "https://10.0.0.2/?secret",
            "https://8.8.8.8",
        ] {
            assert!(ApiBase::parse(url).is_err());
        }
    }
    #[test]
    fn endpoint_preserves_prefix_and_origin() {
        let api = ApiBase::cloud().unwrap();
        assert_eq!(
            api.endpoint(&["a", "b"]).unwrap().as_str(),
            format!("{API_BASE_URL}/a/b")
        );
        for part in ["..", "/other", "https://host"] {
            assert!(api.endpoint(&[part]).is_err())
        }
    }
}

/// Reutiliza la conexión HTTP y evita que una redirección traslade la solicitud a otro origen.
fn client() -> Result<&'static Client, &'static str> {
    static CLIENT: OnceLock<Result<Client, &'static str>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .redirect(Policy::none())
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(10))
                .build()
                .map_err(|_| "CONFIG")
        })
        .as_ref()
        .map_err(|e| *e)
}
/// Distingue límites de frecuencia y fallos transitorios de otros errores HTTP.
fn classify(status: u16, retry_after: bool) -> Result<(), &'static str> {
    match status {
        200..=299 => Ok(()),
        429 => Err("RATE_LIMIT"),
        502..=504 if !retry_after => Err("UNAVAILABLE"),
        _ => Err("HTTP"),
    }
}

/// Traduce el estado HTTP a un código estable para el cliente.
fn check_status(response: &reqwest::Response) -> Result<(), &'static str> {
    classify(
        response.status().as_u16(),
        response
            .headers()
            .contains_key(reqwest::header::RETRY_AFTER),
    )
}

/// Verifica que la página de inicio responda con HTML antes de navegar a ella.
pub async fn check_portal(url: &Url) -> Result<(), &'static str> {
    let response = client()?
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "text/html")
        .send()
        .await
        .map_err(|_| "PORTAL_NETWORK")?;
    check_status(&response).map_err(|e| match e {
        "UNAVAILABLE" => "PORTAL_UNAVAILABLE",
        "RATE_LIMIT" => "RATE_LIMIT",
        _ => "PORTAL_HTTP",
    })?;
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if response.status() != reqwest::StatusCode::OK
        || !content_type
            .split(';')
            .next()
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("text/html"))
    {
        return Err("PORTAL_FORMAT");
    }
    Ok(())
}

#[test]
fn only_transient_gateway_errors_allow_automatic_retry() {
    for status in [502, 503, 504] {
        assert_eq!(classify(status, false), Err("UNAVAILABLE"));
        assert_eq!(classify(status, true), Err("HTTP"));
    }
    for status in [301, 401, 403, 404, 500] {
        assert_eq!(classify(status, false), Err("HTTP"));
    }
    assert_eq!(classify(429, false), Err("RATE_LIMIT"));
    assert_eq!(classify(200, false), Ok(()));
}
