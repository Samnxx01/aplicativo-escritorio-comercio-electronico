import { invoke } from "@tauri-apps/api/core";

export function request(command: "public_routes" | "open_home" | "connection_status"): Promise<unknown> {
  return invoke<unknown>(command);
}
