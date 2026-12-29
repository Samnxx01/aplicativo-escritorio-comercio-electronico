import { useEffect, useState } from "react";
import { request } from "../infrastructure/tauri/ipc";

type Link = { name: string; path: string };
const errors: Record<string, string> = {
  CONFIG: "Configura MABS_API_BASE_URL con la dirección de la API.",
  NETWORK: "No se pudo conectar con el servidor. Comprueba que la API esté disponible.",
  HTTP: "El servidor rechazó la consulta del catálogo público.",
  CATALOG: "El servidor devolvió un catálogo no válido.",
};

export function PublicNavigation() {
  const [links, setLinks] = useState<Link[]>([]);
  const [attempt, setAttempt] = useState(0);
  const [message, setMessage] = useState("Consultando el catálogo…");
  const [hash, setHash] = useState(location.hash);
  useEffect(() => {
    const update = () => setHash(location.hash);
    window.addEventListener("hashchange", update);
    return () => window.removeEventListener("hashchange", update);
  }, []);
  useEffect(() => {
    let active = true;
    setLinks([]);
    setMessage("Consultando el catálogo…");
    request("public_routes").then(data => {
      if (!active) return;
      if (!Array.isArray(data) || !data.every(row => typeof row?.name === "string" && typeof row.path === "string")) throw "CATALOG";
      setLinks(data);
      setMessage(data.length ? "" : "El catálogo no contiene rutas visibles en el menú público.");
    }).catch(error => {
      if (active) setMessage(errors[String(error)] ?? "Abre la versión actualizada de Server Desktop para consultar las rutas.");
    });
    return () => { active = false; };
  }, [attempt]);
  const href = (link: Link) => "#/public/" + encodeURIComponent(link.path);
  const selected = links.find(link => href(link) === hash);
  return <section className="navigation">
    <div>
      <div className="routeHeading">
        <h2>Rutas dinámicas</h2>
        <button onClick={() => setAttempt(n => n + 1)}>Actualizar rutas</button>
      </div>
      <p role="status">{message || "Navegación pública"}</p>
      <nav aria-label="Rutas públicas">
        {links.map(link => <a key={link.path} href={href(link)} aria-current={link === selected ? "page" : undefined}>{link.name}</a>)}
      </nav>
      {selected && <article>
        <strong>{selected.name}</strong> <code>{selected.path}</code>
        <p>La vista de esta ruta aún no está integrada en el escritorio.</p>
        <a href="#/">Volver al catálogo</a>
      </article>}
      <small>Las rutas privadas requieren una sesión autorizada.</small>
    </div>
  </section>;
}
