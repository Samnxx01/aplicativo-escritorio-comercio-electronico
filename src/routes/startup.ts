// Política compartida para fallos transitorios del portal y las consultas.
﻿const transient = new Set(["NETWORK", "PORTAL_NETWORK", "UNAVAILABLE", "PORTAL_UNAVAILABLE"]);

/** Devuelve la espera en milisegundos o null cuando ya no corresponde reintentar. Los errores de permisos quedan fuera. */
export function retryDelay(code: string, retries: number): number | null {
  if (!transient.has(code) || retries >= 2) return null;
  return retries === 0 ? 2000 : 5000;
}

const messages: Record<string, string> = {
  CONFIG: "Verifica la configuración de Azure de esta versión.",
  NETWORK: "No se pudo contactar con la API. Comprueba tu conexión.",
  UNAVAILABLE: "El servicio del catálogo está temporalmente fuera de servicio.",
  HTTP: "El servidor rechazó la consulta del menú.",
  CATALOG: "El catálogo recibido tiene un formato inesperado.",
  NO_HOME: "El catálogo no contiene una página pública de inicio disponible.",
  RATE_LIMIT: "Se alcanzó el límite de consultas. Espera antes de volver a intentarlo.",
  PORTAL_NETWORK: "El catálogo respondió, pero no se pudo conectar con el portal de QA.",
  PORTAL_UNAVAILABLE: "El catálogo respondió, pero el portal de QA está temporalmente fuera de servicio.",
  PORTAL_HTTP: "El portal de QA rechazó la solicitud de inicio.",
  PORTAL_FORMAT: "La respuesta del portal de QA no es una página HTML.",
};

/** Convierte el código en un mensaje público sin incluir respuestas internas del servidor. */
export function explain(code: string): string {
  return Object.prototype.hasOwnProperty.call(messages, code) ? messages[code] : "No se pudo abrir MABS en la ventana de escritorio.";
}

/**
 * Repite únicamente lecturas idempotentes. Hay un intento inicial y hasta dos reintentos.
 * @param read Operación que se puede volver a ejecutar sin duplicar escrituras.
 * @param active Comprueba que la solicitud todavía pertenece a la vista activa.
 * @param waiting Espera indicada en milisegundos antes de comprobar la vigencia otra vez.
 * @throws CANCELLED si la vista deja de estar activa antes de un intento.
 */
export async function recoverRead<T>(
  read: () => Promise<T>,
  active: () => boolean,
  waiting: (delay: number) => Promise<void>,
): Promise<T> {
  for (let attempt = 0; active(); attempt++) {
    try {
      return await read();
    } catch (reason) {
      const delay = retryDelay(String(reason), attempt);
      if (delay === null || !active()) throw reason;
      await waiting(delay);
    }
  }
  throw "CANCELLED";
}
