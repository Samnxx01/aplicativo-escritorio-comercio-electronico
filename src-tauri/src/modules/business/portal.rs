use crate::modules::navigation::services::FRONTEND;
use reqwest::Url;
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::WebviewWindow;
use tokio::time::{Duration, sleep, timeout};

static NEXT: AtomicU64 = AtomicU64::new(1);
pub struct Portal {
    main: WebviewWindow,
    key: String,
}
impl Portal {
    pub fn new(main: WebviewWindow) -> Self {
        Self {
            main,
            key: format!("__mabsRead{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        }
    }
    async fn eval(&self, code: String) -> Result<Value, &'static str> {
        if self
            .main
            .url()
            .map_err(|_| "SESSION")?
            .origin()
            .ascii_serialization()
            != FRONTEND
        {
            return Err("SESSION");
        }
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        self.main
            .eval_with_callback(code, move |s| {
                let _ = tx.try_send(s);
            })
            .map_err(|_| "SESSION")?;
        let raw = timeout(Duration::from_secs(3), rx.recv())
            .await
            .map_err(|_| "NETWORK")?
            .ok_or("SESSION")?;
        serde_json::from_str(&raw).map_err(|_| "FORMAT")
    }
    pub async fn show_document(&self) -> Result<(), &'static str> {
        self.verify().await?;
        if self
            .eval(format!("window.{}?.show() === true", self.key))
            .await?
            == true
        {
            Ok(())
        } else {
            Err("WINDOW")
        }
    }
    pub async fn verify(&self) -> Result<(), &'static str> {
        let url =
            Url::parse(&format!("{FRONTEND}/api/registro/sesion/actual")).map_err(|_| "CONFIG")?;
        let response = self.get(&url).await?;
        if response["ok"] != true || response["usuario"]["estado"] != true {
            return Err("SESSION");
        }
        if self
            .eval(format!("window.{}?.valid() === true", self.key))
            .await?
            == true
        {
            Ok(())
        } else {
            Err("SESSION")
        }
    }
    pub async fn get(&self, url: &Url) -> Result<Value, &'static str> {
        if url.origin().ascii_serialization() != FRONTEND || !url.path().starts_with("/api/") {
            return Err("ORIGIN");
        }
        let path = serde_json::to_string(url.as_str()).map_err(|_| "CONFIG")?;
        let launch = format!("({})(\"{}\",{})", include_str!("portal.js"), self.key, path);
        let started = self.eval(launch).await?;
        if started != true {
            #[cfg(debug_assertions)]
            eprintln!(
                "CLOUD portal unavailable, script returned boolean={}",
                started.is_boolean()
            );
            return Err("SESSION");
        }
        for _ in 0..120 {
            sleep(Duration::from_millis(100)).await;
            let mut result = self
                .eval(format!(
                    "window.{0}?.valid()?window.{0}.take():({{error:'SESSION'}})",
                    self.key
                ))
                .await?;
            if result.is_null() {
                continue;
            }
            if let Some(body) = result.get_mut("body") {
                return Ok(body.take());
            }
            return Err(match result["error"].as_str() {
                Some("SESSION") => "SESSION",
                Some("DENIED") => "DENIED",
                Some("LIMIT") => "LIMIT",
                Some("NETWORK") => "NETWORK",
                Some("RATE_LIMIT") => "RATE_LIMIT",
                Some("UNAVAILABLE") => "UNAVAILABLE",
                Some("HTTP") => "HTTP",
                _ => "FORMAT",
            });
        }
        Err("NETWORK")
    }
}
impl Drop for Portal {
    fn drop(&mut self) {
        let _ = self.main.eval(format!("window.{}?.close()", self.key));
    }
}
