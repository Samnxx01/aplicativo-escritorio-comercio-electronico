import { useEffect, useState } from "react";
import { request } from "../../infrastructure/tauri/ipc";

type Result = { origin: string; visible: number; elapsed_ms: number };
const messages: Record<string, string> = {
  CONFIG: "Revisa la variable MABS_API_BASE_URL y reinicia la aplicación.",
  NETWORK: "No hubo respuesta. Revisa la conexión y vuelve a probar.",
  HTTP: "El servidor rechazó la consulta del catálogo.",
  CATALOG: "El catálogo recibido tiene un formato inesperado.",
};

export function ConnectionPanel() {
  const [attempt, setAttempt] = useState(0);
  const [result, setResult] = useState<Result | string | null>(null);
  useEffect(() => {
    let active = true;
    request("connection_status").then(value => {
      const row = value as Partial<Result> | null;
      if (typeof row?.origin !== "string" || !Number.isSafeInteger(row.visible) ||
          !Number.isSafeInteger(row.elapsed_ms)) throw "CATALOG";
      if (active) setResult(row as Result);
    }).catch(error => {
      if (active) setResult(messages[String(error)] ?? "Abre la aplicación de escritorio para comprobar la API.");
    });
    return () => { active = false; };
  }, [attempt]);
  const data = typeof result === "object" ? result : null;
  return <section aria-label="Conexión a la API">
    <div role="status" className={data ? "ready" : result ? "error" : "loading"}>
      <h2>{data ? "Catálogo disponible" : result ? "Catálogo no disponible" : "Comprobando conexión…"}</h2>
      <p>{data ? data.origin : result?.toString()}</p>
    </div>
    {data && <dl>
      <div><dt>Rutas de menú</dt><dd>{data.visible}</dd></div>
      <div><dt>Tiempo de consulta</dt><dd>{data.elapsed_ms} ms</dd></div>
    </dl>}
    <footer>
      <small>La prueba consulta el catálogo público sin iniciar sesión.</small>
      <button disabled={!result} onClick={() => { setResult(null); setAttempt(n => n + 1); }}>Probar conexión</button>
    </footer>
  </section>;
}
