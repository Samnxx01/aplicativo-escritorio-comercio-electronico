mod infrastructure;
mod modules;
use modules::governance::{
    controllers::desktop_status, repository::PendingGovernance, services::DesktopService,
};
use modules::navigation::controllers::{connection_status, open_home, public_routes};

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
            tauri::WebviewWindowBuilder::from_config(app, config)?
                .on_navigation(modules::navigation::services::allowed_page)
                .build()?;
            Ok(())
        })
        .manage(DesktopService::new(Box::new(PendingGovernance)))
        .invoke_handler(tauri::generate_handler![
            desktop_status,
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
