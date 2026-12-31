// Canal de los comandos públicos del escritorio.
﻿import { invoke } from "@tauri-apps/api/core";

/** Invoca uno de los comandos de navegación indicados en la firma. El consumidor valida el resultado desconocido. */
export function request(command: "public_routes" | "open_home" | "connection_status"): Promise<unknown> {
  return invoke<unknown>(command);
}
