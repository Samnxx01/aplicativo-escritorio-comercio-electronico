import type { StatusRepository } from "../interfaces/statusRepository";

export type DesktopStatus = {
  state: "pending" | "ready";
  mode: "CLOUD" | "HYBRID_LAN" | null;
  establishment: string | null;
};

export async function readStatus(repository: StatusRepository): Promise<DesktopStatus> {
  const response = await repository.read();
  if (!response || typeof response !== "object") throw new Error("Respuesta vacía");
  const { state, mode, establishment } = response as Partial<DesktopStatus>;
  if (
    (state !== "ready" && state !== "pending") ||
    (state === "ready" && (mode === null || establishment === null)) ||
    (state === "pending" && (mode !== null || establishment !== null)) ||
    (mode !== null && mode !== "CLOUD" && mode !== "HYBRID_LAN") ||
    (establishment !== null && (typeof establishment !== "string" || !establishment.trim()))
  ) {
    throw new Error("Estado de gobernanza inválido");
  }
  return { state, mode, establishment };
}
