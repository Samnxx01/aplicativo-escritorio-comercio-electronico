//! Ciclo de vida de las ventanas, menú nativo y comandos disponibles desde el escritorio.
mod infrastructure;
mod modules;
use modules::navigation::controllers::{connection_status, open_home, public_routes};

/// Crea la ventana principal y registra los comandos IPC de Tauri.
/// La ventana principal controla el cierre de las consultas, los documentos y la prueba térmica.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let config = app
                .config()
                .app
                .windows
                .first()
                .ok_or("Falta la configuración de ventana")?;
            let item = tauri::menu::MenuItem::with_id(
                app,
                "business",
                "Módulos CLOUD",
                true,
                Some("Ctrl+Shift+L"),
            )?;
            let test = tauri::menu::MenuItem::with_id(
                app,
                "thermal-test",
                "Probar impresora",
                true,
                None::<&str>,
            )?;
            let menu = tauri::menu::Menu::with_items(app, &[&item, &test])?;
            let handle = app.handle().clone();
            let lifecycle = handle.clone();
            let main = modules::printing::configure(
                tauri::WebviewWindowBuilder::from_config(app, config)?
                    .on_menu_event(move |window, event| {
                        if event.id().as_ref() == "thermal-test" {
                            use tauri::Manager;
                            let app = window.app_handle().clone();
                            tauri::async_runtime::spawn(async move {
                                modules::business::admin_menu::open_test(app).await;
                            });
                        } else if event.id().as_ref() == "business" {
                            use tauri::Manager;
                            let app = window.app_handle().clone();
                            let item = item.clone();
                            tauri::async_runtime::spawn(async move {
                                modules::business::controllers::open(app, item).await;
                            });
                        }
                    })
                    .on_navigation(modules::navigation::services::allowed_page),
                handle,
            )
            .build()?;
            modules::business::admin_menu::watch(main.clone(), menu);
            #[cfg(debug_assertions)]
            if std::env::args().any(|arg| arg == "--check-cloud") {
                let app = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    modules::business::controllers::check_cloud(&app).await;
                    app.exit(0);
                });
            }
            main.on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::Destroyed) {
                    use tauri::Manager;
                    for (label, child) in lifecycle.webview_windows() {
                        if label.starts_with("document-")
                            || label == "thermal-test"
                            || label == "business"
                        {
                            let _ = child.destroy();
                        }
                    }
                    lifecycle.exit(0);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            modules::business::controllers::invoice_preview,
            modules::business::controllers::sale_ticket,
            modules::business::controllers::focus_portal,
            modules::business::controllers::business_query,
            modules::business::controllers::business_access,
            modules::business::controllers::open_operation,
            public_routes,
            connection_status,
            open_home
        ])
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("Error al iniciar Server Desktop: {error}");
        std::process::exit(1);
    }
}
