//! Asistente de Windows incluido en EXE y MSI. Actúa únicamente sobre la ruta instalada y la sesión actual.
#![windows_subsystem = "windows"]
use std::{
    ffi::{OsString, c_void},
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
type Handle = *mut c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32EnumProcesses(ids: *mut u32, bytes: u32, used: *mut u32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn QueryFullProcessImageNameW(h: Handle, flags: u32, path: *mut u16, len: *mut u32) -> i32;
    fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> i32;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn TerminateProcess(h: Handle, status: u32) -> i32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(Handle, isize) -> i32, param: isize) -> i32;
    fn GetWindowThreadProcessId(window: Handle, pid: *mut u32) -> u32;
    fn PostMessageW(window: Handle, msg: u32, w: usize, l: isize) -> i32;
}

/// Obtiene la sesión de Windows de un PID. Si Windows impide identificarla, se descarta el proceso.
fn session(pid: u32) -> Option<u32> {
    let mut id = 0;
    (unsafe { ProcessIdToSessionId(pid, &mut id) } != 0).then_some(id)
}
/// Amplía el arreglo de identificadores mientras Windows llene el búfer completo.
fn processes() -> Vec<u32> {
    let mut ids = vec![0; 1024];
    loop {
        let mut used = 0;
        let size = (ids.len() * 4) as u32;
        if unsafe { K32EnumProcesses(ids.as_mut_ptr(), size, &mut used) } == 0 {
            return vec![];
        }
        if used < size {
            ids.truncate(used as usize / 4);
            return ids;
        }
        ids.resize(ids.len() * 2, 0);
    }
}
/// Abre el proceso con permisos de consulta y espera. Solo solicita terminación en el segundo intento.
/// Comprueba el nombre y la ruta canónica para proteger instalaciones paralelas.
fn matching(pid: u32, target: &Path, can_stop: bool) -> Option<OwnedHandle> {
    const QUERY_AND_WAIT: u32 = 0x1000 | 0x100000;
    let h = unsafe { OpenProcess(QUERY_AND_WAIT | u32::from(can_stop), 0, pid) };
    if h.is_null() {
        return None;
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(h) };
    let mut buf = [0u16; 32768];
    let mut len = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } == 0 {
        return None;
    }
    let file = PathBuf::from(OsString::from_wide(&buf[..len as usize]));
    if file.file_name() != target.file_name() || file.canonicalize().ok()?.as_path() != target {
        return None;
    }
    Some(handle)
}
/// Una espera inmediata con resultado WAIT_TIMEOUT indica que el proceso sigue activo.
fn running(h: &OwnedHandle) -> bool {
    unsafe { WaitForSingleObject(h.as_raw_handle(), 0) == 258 }
}
/// Envía WM_CLOSE a cada ventana superior del PID seleccionado. La devolución permite continuar la enumeración.
unsafe extern "system" fn close_window(window: Handle, param: isize) -> i32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(window, &mut pid);
    }
    if pid == param as u32 {
        unsafe {
            PostMessageW(window, 0x0010, 0, 0);
        }
    }
    1
}
/// Solicita un cierre normal y comparte un plazo de ocho segundos entre las instancias.
/// Conserva los identificadores abiertos y valida de nuevo la ruta antes de forzar el cierre para evitar confundir un PID reutilizado.
fn close(target: &Path) -> bool {
    let Ok(target) = target.canonicalize() else {
        return true;
    };
    if target.file_name() != Some("software-escritorio.exe".as_ref()) {
        return false;
    }
    let Some(current) = session(std::process::id()) else {
        return false;
    };
    let mut apps = vec![];
    for pid in processes() {
        if session(pid) != Some(current) {
            continue;
        }
        if let Some(handle) = matching(pid, &target, false) {
            if running(&handle) {
                unsafe {
                    EnumWindows(close_window, pid as isize);
                }
            }
            apps.push((pid, handle));
        }
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    while apps.iter().any(|(_, h)| running(h)) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100));
    }
    for (pid, original) in &apps {
        if running(original)
            && let Some(h) = matching(*pid, &target, true)
            && running(original)
        {
            unsafe {
                TerminateProcess(h.as_raw_handle(), 1);
            }
        }
    }
    apps.iter()
        .all(|(_, h)| unsafe { WaitForSingleObject(h.as_raw_handle(), 2000) == 0 })
}
/// El instalador pasa la ruta completa. Los códigos de salida son 0 para éxito, 1 para fallo de cierre y 2 si falta la ruta.
fn main() {
    let Some(file) = std::env::args_os().nth(1) else {
        std::process::exit(2)
    };
    if !close(Path::new(&file)) {
        std::process::exit(1);
    }
}
