use reqwest::{Client, Url, redirect::Policy};
use serde::de::DeserializeOwned;
use std::{sync::OnceLock, time::Duration};

#[derive(Clone, Debug, PartialEq)]
pub struct ApiBase(Url);

impl ApiBase {
    pub fn cloud() -> Result<Self, &'static str> {
        let base = std::env::var("MABS_API_BASE_URL")
            .unwrap_or_else(|_| include_str!("../../config/qa-api.txt").trim().to_owned());
        Self::parse(&base, false)
    }

    pub fn lan(base: &str) -> Result<Self, &'static str> {
        Self::parse(base, true)
    }

    fn parse(base: &str, lan: bool) -> Result<Self, &'static str> {
        let url = Url::parse(base).map_err(|_| "CONFIG")?;
        let local = !lan
            && cfg!(debug_assertions)
            && url.scheme() == "http"
            && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if (!local && url.scheme() != "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err("CONFIG");
        }
        // Solo direcciones privadas literales. No resolver nombres LAN desde la WebView.
        if lan
            && !url
                .host_str()
                .and_then(|s| s.parse::<std::net::Ipv4Addr>().ok())
                .is_some_and(|ip| ip.is_private())
        {
            return Err("CONFIG");
        }
        Ok(Self(url))
    }

    pub fn origin(&self) -> String {
        self.0.origin().ascii_serialization()
    }

    fn endpoint(&self, segments: &[&str]) -> Result<Url, &'static str> {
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

    pub async fn read<T: DeserializeOwned>(&self, segments: &[&str]) -> Result<T, &'static str> {
        static CLIENT: OnceLock<Result<Client, &'static str>> = OnceLock::new();
        let client = CLIENT
            .get_or_init(|| {
                Client::builder()
                    .redirect(Policy::none())
                    .connect_timeout(Duration::from_secs(5))
                    .timeout(Duration::from_secs(10))
                    .build()
                    .map_err(|_| "CONFIG")
            })
            .as_ref()
            .map_err(|e| *e)?;
        let mut response = client
            .get(self.endpoint(segments)?)
            .send()
            .await
            .map_err(|_| "NETWORK")?;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_untrusted_lan_destinations() {
        for url in [
            "https://example.org",
            "http://192.168.1.2",
            "https://127.0.0.1",
            "https://169.254.169.254",
            "https://user@10.0.0.1",
            "https://10.0.0.2/?secret",
            "https://8.8.8.8",
        ] {
            assert!(ApiBase::lan(url).is_err());
        }
    }
    #[test]
    fn endpoint_preserves_prefix_and_origin() {
        let api = ApiBase::lan("https://192.168.1.2:9443/api/").unwrap();
        assert_eq!(
            api.endpoint(&["a", "b"]).unwrap().as_str(),
            "https://192.168.1.2:9443/api/a/b"
        );
        for part in ["..", "/other", "https://host"] {
            assert!(api.endpoint(&[part]).is_err())
        }
    }
}
