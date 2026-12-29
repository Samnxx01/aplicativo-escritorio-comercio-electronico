import { useEffect, useState } from "react";
import { request } from "../infrastructure/tauri/ipc";
import { ConnectionPanel } from "../modules/governance/ConnectionPanel";

const messages: Record<string, string> = {
  CONFIG: "Revisa la dirección de la API en MABS_API_BASE_URL.",
  NETWORK: "No se pudo contactar con la API. Comprueba tu conexión.",
  HTTP: "El servidor rechazó la consulta del menú.",
  CATALOG: "El catálogo recibido tiene un formato inesperado.",
  NO_HOME: "El catálogo no contiene una página pública de inicio disponible.",
};

export function PublicNavigation() {
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let active = true;
    const task = window.setTimeout(() => {
      request("open_home").catch(reason => {
        if (active) setError(messages[String(reason)] ?? "No se pudo abrir MABS en la ventana de escritorio.");
      });
    }, 0);
    return () => { active = false; clearTimeout(task); };
  }, [attempt]);
  return <main>
    <div className="brand">MABS <span>Server Desktop</span></div>
    {error ? <>
      <section>
        <div role="alert"><h1>No fue posible iniciar</h1><p>{error}</p></div>
        <footer><button onClick={() => { setError(""); setAttempt(n => n + 1); }}>Reintentar</button></footer>
      </section>
      <ConnectionPanel />
    </> : <div role="status"><progress aria-label="Cargando" /><p>Abriendo MABS…</p></div>}
  </main>;
}
