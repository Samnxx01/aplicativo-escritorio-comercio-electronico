// Selección de la vista local de la ventana.
import { ThermalTest } from "./modules/ThermalTest";
﻿import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauri } from "@tauri-apps/api/core";
import { PublicNavigation } from "./routes/PublicNavigation";
import { Business } from "./modules/business/Business";
import "./App.css";
import "./modules/business/business.css";

/** Selecciona arranque, consultas o prueba térmica. Rust valida por separado el acceso a los comandos privados. */
export default function App() {
  const label = isTauri() ? getCurrentWindow().label : "main";
  if (label === "thermal-test") return <ThermalTest />;
  return label === "business" ? <Business /> : <PublicNavigation />;
}
