import { request } from "../../../infrastructure/tauri/ipc";
import type { StatusRepository } from "../interfaces/statusRepository";

export const nativeStatus: StatusRepository = {
  read: () => request("desktop_status"),
};
