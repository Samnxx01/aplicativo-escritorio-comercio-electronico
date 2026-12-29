import { PublicNavigation } from "./routes/PublicNavigation";
import { useStatus } from "./modules/governance/hooks/useStatus";
import { nativeStatus } from "./modules/governance/repository/nativeStatus";
import "./App.css";

const messages = {
  pending: ["Configuración pendiente", "Este equipo aún no tiene una configuración autorizada. Vuelve a consultar cuando esté disponible."],
  ready: ["Configuración autorizada", "Consulta la configuración asignada a este equipo."],
  loading: ["Consultando estado…", "Verificando la configuración del equipo."],
  error: ["Estado no disponible", "No se pudo consultar el estado. Abre Server Desktop desde la aplicación instalada y vuelve a intentarlo."],
};

export default function App() {
  const { view, refresh } = useStatus(nativeStatus);
  const status = view.phase === "loaded" ? view.status : undefined;
  const phase = view.phase === "loaded" ? view.status.state : view.phase;
  const [title, detail] = messages[phase];
  const unavailable = status ? "Sin asignar" : "—";

  return (
    <>
      <header>
        <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
          <rect width="32" height="32" fill="#5eead4" rx="8" />
          <path d="M8 10h16v5H8zM8 18h16v5H8z" fill="#113048" />
          <path d="M10 12.5h3m-3 8h3" stroke="white" strokeWidth="1.5" />
        </svg>
        Server Desktop
      </header>
      <main>
        <h1>Inicio</h1><PublicNavigation /><h3>Gobernanza del equipo</h3>
        <section aria-label="Configuración del equipo">
          <div className={phase} role="status">
            <h2>{title}</h2>
            <p>{detail}</p>
          </div>
          <dl>
            <div><dt>Establecimiento</dt><dd>{status?.establishment ?? unavailable}</dd></div>
            <div><dt>Modo autorizado</dt><dd>{status?.mode ?? unavailable}</dd></div>
          </dl>
          <footer>
            <small>La configuración se administra de forma centralizada.</small>
            <button onClick={refresh} disabled={phase === "loading"}>
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                <path d="M20 10a8 8 0 1 0 0 5M20 4v6h-6" />
              </svg>
              {phase === "error" ? "Reintentar" : "Consultar estado"}
            </button>
          </footer>
        </section>
      </main>
    </>
  );
}


