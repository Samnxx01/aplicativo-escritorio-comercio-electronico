//! Visibilidad del menú nativo. La ruta y la sesión deben autorizarlo por separado.
use crate::modules::navigation::services::{FRONTEND, allowed_page};
use tauri::{AppHandle, Manager, WebviewWindow, menu::Menu};
use tokio::time::{Duration, Instant, sleep, timeout};

/// El enrutador web reserva /admin y sus descendientes para AdminLayout.
/// Un parámetro de retorno en el login nunca convierte una página pública en privada.
fn private_route(url: &reqwest::Url) -> bool {
    allowed_page(url)
        && url.origin().ascii_serialization() == FRONTEND
        && (url.path() == "/admin" || url.path().starts_with("/admin/"))
}

pub(super) fn require_private(main: &WebviewWindow) -> Result<(), &'static str> {
    if main.url().is_ok_and(|url| private_route(&url)) {
        Ok(())
    } else {
        Err("FORBIDDEN")
    }
}

/// Retira los atajos junto con la barra y descarta los datos de las ventanas privadas.
pub(super) fn revoke(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        if main.menu().is_some() {
            let _ = main.remove_menu();
        }
    }
    for (label, child) in app.webview_windows() {
        if label == "business" || label == "thermal-test" || label.starts_with("document-") {
            let _ = child.destroy();
        }
    }
}

/// Las transiciones de React Router pueden cambiar la URL sin recargar WebView2.
/// Se observa la ruta localmente y se revalida la sesión solo en la zona administrativa.
pub(crate) fn watch(main: WebviewWindow, menu: Menu<tauri::Wry>) {
    tauri::async_runtime::spawn(async move {
        let app = main.app_handle().clone();
        let tick = Duration::from_millis(250);
        let mut next = Instant::now();
        let mut last = None;
        loop {
            sleep(tick).await;
            if app.get_webview_window("main").is_none() {
                break;
            }
            let path = main
                .url()
                .ok()
                .filter(private_route)
                .map(|url| url.path().to_owned());
            if path.is_none() {
                if last.take().is_some() || main.menu().is_some() {
                    revoke(&app);
                }
                continue;
            }
            if last == path && Instant::now() < next {
                continue;
            }
            last = path;
            // Mantener la vigilancia de la URL incluso si la API tarda en responder.
            let check = super::controllers::check(&app);
            tokio::pin!(check);
            let permitted = loop {
                if let Ok(result) = timeout(tick, &mut check).await {
                    break result.is_ok();
                }
                if require_private(&main).is_err() {
                    break false;
                }
            };
            if permitted && require_private(&main).is_ok() {
                if main.menu().is_none() {
                    let _ = main.set_menu(menu.clone());
                }
            } else {
                revoke(&app);
            }
            next = Instant::now() + Duration::from_secs(30);
        }
    });
}

/// El evento de teclado puede coincidir con un cambio de usuario. Verificar otra vez al pulsar.
pub(crate) async fn open_test(app: AppHandle) {
    if super::controllers::check(&app).await.is_err() {
        revoke(&app);
        return;
    }
    if crate::modules::printing::test_page(app).is_err() {
        eprintln!("No se pudo abrir la prueba de impresora");
    }
}

#[test]
fn menu_requires_admin_path_on_the_portal() {
    let allowed =
        |path: &str| private_route(&reqwest::Url::parse(&format!("{FRONTEND}{path}")).unwrap());
    for path in [
        "/",
        "/public/render/home",
        "/public/render/login?next=/admin",
        "/administracion",
        "/admin-public",
        "/login#/admin",
        "/admin/../public",
    ] {
        assert!(!allowed(path));
    }
    for path in ["/admin", "/admin/", "/admin/dinamic/inventario?tab=1"] {
        assert!(allowed(path));
    }
    assert!(!private_route(
        &reqwest::Url::parse("https://other.invalid/admin").unwrap()
    ));
}
