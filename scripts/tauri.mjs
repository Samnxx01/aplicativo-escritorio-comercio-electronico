// Inicia la CLI de Tauri con el entorno de Rust disponible en la terminal actual.
﻿import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";

// Conserva la instalación seleccionada por el usuario y cubre terminales
// que se abrieron antes de instalar Rust con rustup.
const cargo = process.platform === "win32" ? "cargo.exe" : "cargo";
const path = process.env.PATH ?? "";
const hasCargo = path.split(delimiter).some(dir => dir && existsSync(join(dir, cargo)));
if (!hasCargo) {
  const home = process.env.CARGO_HOME || join(homedir(), ".cargo");
  const bin = join(home, "bin");
  if (existsSync(join(bin, cargo))) {
    process.env.PATH = path ? bin + delimiter + path : bin;
  } else if (["dev", "build", "bundle"].includes(process.argv[2])) {
    console.error("No se encontró Cargo. Instala Rust mediante rustup o configura CARGO_HOME.");
    process.exit(1);
  }
}

await import("@tauri-apps/cli/tauri.js");
