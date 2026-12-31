//! Puente de lectura con el documento del portal. Cada operación utiliza una clave temporal distinta.
use crate::modules::navigation::services::FRONTEND;
use reqwest::Url;
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::WebviewWindow;
use tokio::time::{Duration, sleep, timeout};

static NEXT: AtomicU64 = AtomicU64::new(1);
/// Identifica la ventana y el estado temporal de una operación en WebView2.
pub struct Portal {
    main: WebviewWindow,
    key: String,
}
impl Portal {
    /// Reserva una clave para que dos consultas concurrentes no compartan resultados.
    pub fn new(main: WebviewWindow) -> Self {
        Self {
            main,
            key: format!("__mabsRead{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        }
    }
    /// Comprueba el origen antes de evaluar código local y limita la espera del callback a tres segundos.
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
    /// Revalida la sesión antes de abrir el documento pendiente.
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
    /// Consulta la identidad activa y verifica que el puente no haya detectado un cambio de cuenta.
    pub async fn verify(&self) -> Result<(), &'static str> {
        let url = Url::parse(&format!(
            "{}/registro/sesion/actual",
            crate::infrastructure::env::API_PROXY_URL
        ))
        .map_err(|_| "CONFIG")?;
        let response = self.get(&url).await?;
        super::services::validate_session(&response)?;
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
    /// Solo acepta rutas de API en el origen del portal. Serializa los argumentos antes de inyectarlos.
    /// Espera hasta 120 consultas de estado y reduce los fallos a códigos conocidos.
    pub async fn get(&self, url: &Url) -> Result<Value, &'static str> {
        if url.origin().ascii_serialization() != FRONTEND || !url.path().starts_with("/api/") {
            return Err("ORIGIN");
        }
        let path = serde_json::to_string(url.as_str()).map_err(|_| "CONFIG")?;
        let origin = serde_json::to_string(FRONTEND).map_err(|_| "CONFIG")?;
        let launch = format!(
            "({})(\"{}\",{},{})",
            include_str!("portal.js"),
            self.key,
            path,
            origin
        );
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
    /// Solicita la limpieza del estado temporal al liberar el puente.
    fn drop(&mut self) {
        let _ = self.main.eval(format!("window.{}?.close()", self.key));
    }
}
