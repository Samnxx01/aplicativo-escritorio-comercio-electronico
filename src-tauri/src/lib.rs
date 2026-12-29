mod modules;
use modules::governance::{
    controllers::desktop_status, repository::PendingGovernance, services::DesktopService,
};
use modules::navigation::controllers::public_routes;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .manage(DesktopService::new(Box::new(PendingGovernance)))
        .invoke_handler(tauri::generate_handler![desktop_status, public_routes])
        .run(tauri::generate_context!());
    if let Err(error) = app {
        eprintln!("Error al iniciar Server Desktop: {error}");
        std::process::exit(1);
    }
}
