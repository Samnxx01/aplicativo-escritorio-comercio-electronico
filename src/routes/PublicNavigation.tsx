// Arranque local previo a la navegación al sitio remoto.
﻿import { useEffect, useState } from "react";
import { request } from "../infrastructure/tauri/ipc";
import { ConnectionPanel } from "../modules/governance/ConnectionPanel";
import { explain, retryDelay } from "./startup";

type Startup = { phase: "opening" } | { phase: "waiting" | "failed"; code: string; retries: number };

/** Solicita a Rust la apertura del inicio y permite diagnosticar los fallos de conexión. */
export function PublicNavigation() {
  const [state, setState] = useState<Startup>({ phase: "opening" });
  const [attempt, setAttempt] = useState(0);
  const [diagnostics, setDiagnostics] = useState(false);
  useEffect(() => {
    let active = true;
    let timer: number;
    /** Programa otro intento solo si el error es transitorio y la vista continúa montada. */
    async function open(retries: number) {
      if (!active) return;
      setState({ phase: "opening" });
      try {
        await request("open_home");
      } catch (reason) {
        if (!active) return;
        const code = String(reason);
        const delay = retryDelay(code, retries);
        if (delay === null) {
          setState({ phase: "failed", code, retries });
          return;
        }
        setState({ phase: "waiting", code, retries });
        timer = window.setTimeout(() => open(retries + 1), delay);
      }
    }
    timer = window.setTimeout(() => open(0), 0);
    return () => { active = false; clearTimeout(timer); };
  }, [attempt]);
  /** Descarta el diagnóstico anterior e inicia un nuevo ciclo a petición del usuario. */
  function restart() {
    setDiagnostics(false);
    setState({ phase: "opening" });
    setAttempt(n => n + 1);
  }
  return <main>
    <div className="brand">MABS <span>Server Desktop</span></div>
    {state.phase === "opening" ? <div role="status">
      <progress aria-label="Cargando" /><p>Abriendo MABS…</p>
    </div> : <>
      <section>
        <div role="alert">
          <h1>{state.phase === "waiting" ? "Recuperando la conexión" : "No fue posible iniciar"}</h1>
          <p>{explain(state.code)}</p>
          {state.phase === "waiting" && <p>Próximo reintento automático · {state.retries + 1} de 2</p>}
        </div>
        <footer>
          <button onClick={restart}>Reintentar ahora</button>
          {state.phase === "failed" && !diagnostics && <button onClick={() => setDiagnostics(true)}>Diagnóstico de API</button>}
        </footer>
      </section>
      {diagnostics && <ConnectionPanel />}
    </>}
  </main>;
}
