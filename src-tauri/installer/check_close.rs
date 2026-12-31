//! Prueba de aislamiento en Windows con copias temporales del propio ejecutable de pruebas.
// rustc --edition=2024 --test installer/check_close.rs -o target/installer/check.exe
use std::{
    fs,
    process::{Child, Command},
    time::Duration,
};
/// Proceso simulado que se recoge al salir del ámbito, incluso si falla una aserción.
struct Fixture(Child);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
/// Solo las copias hijas esperan en segundo plano para simular una aplicación sin ventanas.
#[test]
fn simulated_background_app() {
    if std::env::var_os("MABS_CLOSE_TEST").is_some() {
        std::thread::sleep(Duration::from_secs(35));
    }
}
/// Comprueba dos instancias objetivo, otra instalación con el mismo nombre y la repetición del cierre.
#[test]
fn closes_only_instances_at_install_path() {
    let exe = std::env::current_exe().unwrap();
    let helper = exe.with_file_name("close.exe");
    let root = exe.with_file_name(format!("test close {}", std::process::id()));
    let installed = root.join("Server Desktop/software-escritorio.exe");
    let separate = root.join("other/software-escritorio.exe");
    for file in [&installed, &separate] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::copy(&exe, file).unwrap();
    }
    let launch = |path: &std::path::Path| {
        Fixture(
            Command::new(path)
                .env("MABS_CLOSE_TEST", "1")
                .args(["--exact", "simulated_background_app"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap(),
        )
    };
    {
        let mut first = launch(&installed);
        let mut second = launch(&installed);
        let mut other = launch(&separate);
        std::thread::sleep(Duration::from_millis(400));
        assert!(first.0.try_wait().unwrap().is_none() && second.0.try_wait().unwrap().is_none());
        assert!(
            Command::new(&helper)
                .arg(&installed)
                .status()
                .unwrap()
                .success()
        );
        assert!(first.0.try_wait().unwrap().is_some() && second.0.try_wait().unwrap().is_some());
        assert!(other.0.try_wait().unwrap().is_none());
        assert!(
            Command::new(&helper)
                .arg(&installed)
                .status()
                .unwrap()
                .success()
        );
    }
    for file in [&installed, &separate] {
        fs::remove_file(file).unwrap();
        fs::remove_dir(file.parent().unwrap()).unwrap();
    }
    fs::remove_dir(root).unwrap();
}
