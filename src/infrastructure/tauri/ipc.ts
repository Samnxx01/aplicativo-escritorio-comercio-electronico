import { invoke } from "@tauri-apps/api/core";

export function request(command: "desktop_status" | "public_routes"): Promise<unknown> {
  return invoke<unknown>(command);
}
