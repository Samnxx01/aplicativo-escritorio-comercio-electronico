// En Windows la compilación de distribución abre la aplicación sin una consola adicional.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    software_escritorio_lib::run()
}
