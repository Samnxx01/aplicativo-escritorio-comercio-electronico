//! Configuración de compilación compartida por desarrollo, pruebas y paquetes de Windows.
mod env_config;

/// Valida el archivo .env antes de exportar sus valores a Rust.
/// En Windows compila el asistente por separado para poder cerrar la aplicación incluso durante su desinstalación.
fn main() {
    println!("cargo:rerun-if-changed=../.env");
    let source = std::fs::read_to_string("../.env").expect("Falta el archivo .env de la raíz");
    let settings = env_config::parse(&source).expect("Configuración pública .env inválida");
    for (key, value) in settings {
        println!("cargo:rustc-env={key}={value}");
    }
    println!("cargo:rerun-if-changed=installer/close.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        std::fs::create_dir_all("target/installer").unwrap();
        let helper =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("close.exe");
        let result = std::process::Command::new(std::env::var_os("RUSTC").unwrap())
            .args([
                "--edition=2024",
                "--target",
                &std::env::var("TARGET").unwrap(),
                "-C",
                "opt-level=s",
                "-C",
                "strip=symbols",
                "installer/close.rs",
                "-o",
            ])
            .arg(&helper)
            .status()
            .expect("No se pudo compilar el asistente de cierre");
        assert!(result.success(), "Falló el asistente de cierre");
        let bundled = "target/installer/close.exe";
        if std::fs::read(bundled).ok() != Some(std::fs::read(&helper).unwrap()) {
            std::fs::copy(helper, bundled).expect("No se pudo preparar el asistente de cierre");
        }
    }
    tauri_build::build()
}
