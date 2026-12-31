//! Ventanas de documentos web y diagnóstico de papel térmico.
use crate::modules::navigation::services::{FRONTEND, local_page};
use reqwest::Url;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, webview::NewWindowResponse};

static NEXT_DOCUMENT: AtomicU64 = AtomicU64::new(1);

/// Comprueba que el documento temporal sea un blob del portal con un identificador válido.
fn is_document(url: &Url) -> bool {
    if url.scheme() != "blob" || url.query().is_some() || url.fragment().is_some() {
        return false;
    }
    let Some(id) = url
        .path()
        .strip_prefix(FRONTEND)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return false;
    };
    id.len() == 36
        && id.bytes().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// Limita cada ventana emergente al documento solicitado e impide ventanas anidadas.
pub fn configure<'a>(
    builder: WebviewWindowBuilder<'a, tauri::Wry, tauri::App>,
    app: tauri::AppHandle,
) -> WebviewWindowBuilder<'a, tauri::Wry, tauri::App> {
    builder.on_new_window(move |url, features| {
        if !is_document(&url) {
            return NewWindowResponse::Deny;
        }
        let Ok(blank) = Url::parse("about:blank") else {
            return NewWindowResponse::Deny;
        };
        let label = format!("document-{}", NEXT_DOCUMENT.fetch_add(1, Ordering::Relaxed));
        let child = WebviewWindowBuilder::new(&app, label, WebviewUrl::External(blank))
            .window_features(features)
            .title("MABS · Documento")
            .inner_size(920., 720.)
            .on_navigation(move |next| next.as_str() == "about:blank" || next == &url)
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .build();
        match child {
            Ok(window) => NewWindowResponse::Create { window },
            Err(_) => NewWindowResponse::Deny,
        }
    })
}

/// Enfoca la prueba térmica existente o crea una ventana local sin acceder a ventas.
pub fn test_page(app: tauri::AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("thermal-test") {
        window.unminimize()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(&app, "thermal-test", WebviewUrl::App("index.html".into()))
        .title("MABS · Prueba de impresora")
        .inner_size(540., 680.)
        .min_inner_size(360., 480.)
        .on_navigation(local_page)
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qa_document_only() {
        let id = "12345678-1234-1234-1234-123456789abc";
        let valid = format!("blob:{FRONTEND}/{id}");
        assert!(is_document(&Url::parse(&valid).unwrap()));
        for invalid in [
            format!("{FRONTEND}/{id}"),
            format!("blob:{FRONTEND}.example.org/{id}"),
            format!("blob:https://tauri.localhost/{id}"),
            format!("{valid}?x=1"),
            format!("{valid}#x"),
            format!("blob:{FRONTEND}/../{id}"),
            "about:blank".into(),
            "blob:null/test".into(),
            "data:text/html,test".into(),
        ] {
            assert!(!is_document(&Url::parse(&invalid).unwrap()))
        }
    }
}
