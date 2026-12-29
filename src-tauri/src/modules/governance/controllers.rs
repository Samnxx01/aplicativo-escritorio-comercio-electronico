use super::{
    models::{DesktopStatus, GovernanceError},
    services::DesktopService,
};

#[tauri::command]
pub fn desktop_status(
    service: tauri::State<'_, DesktopService>,
) -> Result<DesktopStatus, GovernanceError> {
    service.status()
}
