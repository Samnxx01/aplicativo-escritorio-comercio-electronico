import { invoke } from "@tauri-apps/api/core";

export function request(command: "desktop_status" | "public_routes" | "open_home" | "connection_status"): Promise<unknown> {
  return invoke<unknown>(command);
}
