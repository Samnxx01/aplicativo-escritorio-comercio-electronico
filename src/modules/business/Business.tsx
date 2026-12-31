// Estado y eventos de la ventana privada. Las operaciones web y las consultas nativas se autorizan por separado.
﻿import { recoverRead } from "../../routes/startup";
import { excel, pdf } from "./catalogExport";
import { CountSheet } from "./CountSheet";
import { useEffect, useMemo, useRef, useState } from "react";
import { planChecks, diagnosticCode, exactProduct, modules, related, type Operation, search, type Module, type Table } from "./models";
import { printKardex } from "./kardex";
import { printReceipt } from "./ticket";
import { accessReport, previewInvoice, readTicket, focusPortal, checkAccess, openOperation, readModule } from "./repository";

const errors: Record<string, string> = {
  SESSION: "Inicia sesión con Ingresar en la ventana principal y vuelve a consultar. Se necesita una sesión de QA compatible.",
  DENIED: "No se pudo autorizar la consulta con el alcance de tu cuenta.",
  ORIGIN: "La sesión privada requiere la API de Azure configurada para QA.",
  FORBIDDEN: "Abre Módulos CLOUD desde el menú de Server Desktop.",
  STORAGE: "No se pudo leer o actualizar la copia de SQLite.",
  EMPTY: "Todavía no hay una copia local. Actualiza el catálogo con conexión.",
  FORMAT: "La respuesta del servidor no coincide con las columnas de esta consulta.",
  LIMIT: "El catálogo supera el límite de esta versión. Se conserva la copia anterior.",
  RATE_LIMIT: "Se alcanzó el límite de solicitudes. Espera antes de volver a consultar.",
  OFFLINE: "Sin conexión. Al recuperar la red se comprobarán la sesión y los permisos.",
  UNAVAILABLE: "Azure no está disponible temporalmente. Vuelve a intentarlo más tarde.",
  NETWORK: "No hay conexión con la API.",
  HTTP: "El servidor rechazó la consulta.",
  CONFIG: "Comprueba la configuración de la API.",
  CATALOG: "La respuesta no es válida o supera el tamaño permitido.",
  NOT_ACCEPTED: "La factura no figura como aceptada en este lote. Actualiza la consulta.",
  STALE: "El registro ya no se identifica en este lote. Actualiza la consulta y vuelve a seleccionarlo.",
  WINDOW: "No se pudo activar la ventana principal.",
  LOCKED: "Vuelve a validar tu sesión para continuar.",
};
const money = new Intl.NumberFormat("es-CO", { style: "currency", currency: "COP", maximumFractionDigits: 2 });
/** Aplica el formato de presentación por módulo sin cambiar los valores usados al validar documentos. */
function formatCell(id: Module, row: string[], index: number) {
  const value = row[index];
  if (id === "products" && index === 3 && row[4] === "COP" && value && Number.isFinite(+value)) return money.format(+value);
  return value;
}
const size = 15;
/** Coordina menú, lotes y documentos. El contador de solicitudes evita que una respuesta antigua restaure una vista bloqueada. */
export function Business() {
  const [current, choose] = useState<Module>("products");
  const [data, setData] = useState<Table>();
  const [error, setError] = useState("");
  const [events, setEvents] = useState<string[]>([]);
  /** Mantiene en memoria hasta diez códigos de diagnóstico con hora UTC, sin guardar el contenido de la consulta. */
  function record(value: unknown) {
    const entry = new Date().toISOString() + " · " + diagnosticCode(value);
    setEvents(previous => [entry, ...previous].slice(0, 10));
  }
  useEffect(() => {
    if (error && error !== "LOCKED") record(error);
  }, [error]);
  const diagnostics = events.length > 0 && <details className="cloud-log">
    <summary>Diagnóstico de la ventana</summary>
    <p>Últimos errores en UTC. Se eliminan al cerrar esta ventana.</p>
    <pre>{events.join("\n")}</pre>
    <button className="secondary" onClick={() => setEvents([])}>Limpiar registro</button>
  </details>;
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState("");
  const [batch, setBatch] = useState(1);
  const [page, setPage] = useState(0);
  const [sort, setSort] = useState({ column: -1, desc: false });
  const [detail, setDetail] = useState<string[]>();
  const sequence = useRef(0);
  const disconnected = useRef(!navigator.onLine);
  const [retry, setRetry] = useState(0);
  const [exportStatus, setExportStatus] = useState("");
  const [exporting, setExporting] = useState(false);
  const [checks, setChecks] = useState<string[]>([]);
  const [roll, setRoll] = useState<58|80>(80);
  const [scan, setScan] = useState("");
  const [authorized, allow] = useState(false);
  const [items, setItems] = useState<Operation[]>([]);
  const [home, setHome] = useState(true);
  const visible = authorized ? modules : [];
  const links = home ? items : related(current, items);
  const filtered = search(links.map(o => [o.group, o.name, o.path]), home ? query : "", -1, false);
  /** Entrega la ruta seleccionada a Rust para verificar de nuevo el menú antes de navegar. */
  async function launch(path: string) {
    const seq = ++sequence.current;
    setLoading(true); setError("");
    try { await openOperation(path); }
    catch (reason) {
      if (seq === sequence.current) {
        clear(); setItems([]); allow(false); setError(String(reason) === "CANCELLED" ? "OFFLINE" : String(reason));
      }
    } finally { if (seq === sequence.current) setLoading(false); }
  }
  const isPublic = current === "products";
  const [, title, description, group] = modules.find(m => m[0] === current)!;
  const matches = useMemo(() => search(data?.rows ?? [], query, sort.column, sort.desc), [data, query, sort]);
  const pages = Math.max(1, Math.ceil(matches.length / size));

  /** Permite reintentos de lectura mientras coincidan el número de solicitud y el estado de conexión. */
  function readWithRecovery<T>(seq: number, read: () => Promise<T>) {
    return recoverRead(read, () => seq === sequence.current && navigator.onLine,
      async delay => {
        setRetry(delay);
        await new Promise<void>(resolve => window.setTimeout(resolve, delay));
        if (seq === sequence.current) setRetry(0);
      });
  }
  /** Descarta datos visibles, selección y filtros antes de cambiar de contexto. */
  function clear() {
    setChecks([]); setRetry(0); setScan(""); setExportStatus(""); setExporting(false);
    setDetail(undefined); setData(undefined); setQuery(""); setPage(0);
    setSort({ column: -1, desc: false });
  }
  /** Solicita el primer lote por módulo de forma secuencial. Omite vistas sin GET confirmado y conserva solo estados en el resumen. */
  async function verifyModules() {
    const seq=++sequence.current;
    clear(); setLoading(true); setError("");
    try {
      const {items:menu,unconfirmed}=await accessReport();
      if(seq!==sequence.current) return;
      setItems(menu);
      const candidates=planChecks(menu,unconfirmed);
      for (const {id,name,skip} of candidates) {
        if(seq!==sequence.current) return;
        if(skip){
          setChecks(previous=>[...previous,name+" · "+skip]);
          continue;
        }
        let status = "Lectura correcta";
        try {
          const table=await readModule(id);
          if(!table.rows.length) status="Sin registros";
        } catch(reason) {
          const code=diagnosticCode(reason);
          if(!["FORMAT","DENIED","HTTP","LIMIT"].includes(code)) throw reason;
          status=code==="DENIED" ? "Acceso denegado durante la consulta" : errors[code];
        }
        if(seq!==sequence.current) return;
        setChecks(previous=>[...previous,name+" · "+status]);
      }
    } catch(reason) {
      if(seq===sequence.current){clear(); setItems([]); allow(false); setError(String(reason));}
    } finally {if(seq===sequence.current) setLoading(false);}
  }
  /**
   * Revalida el documento de ventas o DIAN, o el lote de Kardex, antes de abrir la impresión.
   * @param row Fila seleccionada. Kardex usa todas las coincidencias del lote y admite una fila vacía.
   */
  async function printRecord(row:string[]=[]) {
    if(loading || !data || !["sales","dian","kardex"].includes(current)) return;
    const seq=++sequence.current;
    setLoading(true); setError("");
    try {
      if(current==="kardex"){
        const fresh=await readModule("kardex",false,batch);
        if(seq===sequence.current && document.hasFocus()) printKardex(data,fresh,batch,query,sort);
        return;
      }
      if (current==="dian") {await previewInvoice(row,batch);return;}
      const sale=await readTicket(row,batch);
      if(seq===sequence.current && document.hasFocus()) printReceipt(sale,roll);
    } catch(reason) {
      if(seq!==sequence.current) return;
      setDetail(undefined);
      if(["SESSION","DENIED"].includes(String(reason))){clear();setItems([]);allow(false);}
      setError(String(reason));
    } finally {if(seq===sequence.current) setLoading(false);}
  }
  /** Genera el archivo del catálogo filtrado y vuelve a comprobar el acceso antes de iniciar la descarga. */
  async function download(format: "pdf" | "xlsx") {
    if (!isPublic || !data || !matches.length || exporting) return;
    const seq = sequence.current;
    setExporting(true); setExportStatus("Preparando archivo…");
    try {
      const report = {...data, rows:matches};
      const bytes = await (format === "pdf" ? pdf(report) : excel(report));
      if (seq !== sequence.current) return;
      const access = await accessReport();
      if (seq !== sequence.current) return;
      if (access.unconfirmed.includes("products") || (data.cached && !related("products",access.items).length)) throw "DENIED";
      const type = format === "pdf" ? "application/pdf" : "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
      const url = URL.createObjectURL(new Blob([bytes], {type}));
      const link = document.createElement("a");
      link.download = "MABS-Productos-" + Date.now() + "." + format;
      link.href = url;
      document.body.appendChild(link);
      link.click(); link.remove();
      window.setTimeout(() => URL.revokeObjectURL(url),60000);
      setExportStatus("Descarga solicitada. Revisa las descargas de Windows.");
    } catch (reason) {
      if (seq !== sequence.current) return;
      if (["SESSION","DENIED"].includes(String(reason))) {
        clear(); setItems([]); allow(false); setError(String(reason));
      } else { record("EXPORT"); setExportStatus("No se pudo exportar. Comprueba la conexión e inténtalo de nuevo."); }
    } finally { if (seq === sequence.current) setExporting(false); }
  }
  /**
   * Solicita un lote y descarta respuestas de consultas anteriores.
   * @param id Identificador de consulta registrado en Rust.
   * @param offline Solicita la copia de Productos. La sesión sigue requiriendo conexión.
   * @param nextBatch Número de página del backend, contado desde uno.
   */
  async function load(id: Module, offline = false, nextBatch = 1) {
    const seq = ++sequence.current;
    clear(); setHome(false); setBatch(nextBatch); choose(id); setLoading(true); setError("");
    try {
      const table = await readWithRecovery(seq, () => readModule(id, offline, nextBatch));
      if (seq === sequence.current) setData(table);
    } catch (reason) {
      if (seq === sequence.current) {
        if (["SESSION", "NETWORK", "UNAVAILABLE", "CANCELLED"].includes(String(reason))) { setItems([]); allow(false); }
        setError(String(reason) === "CANCELLED" ? "OFFLINE" : String(reason));
      }
    } finally {
      if (seq === sequence.current) setLoading(false);
    }
  }
  useEffect(() => {
    const timer = setTimeout(() => { if (document.hasFocus()) void validate(); else setError("LOCKED"); }, 0);
    return () => { clearTimeout(timer); sequence.current++; };
  }, []);
  useEffect(() => {
    // Invalidar la secuencia también descarta respuestas que lleguen después de perder el foco.
    const lock = () => {
      disconnected.current = !navigator.onLine;
      sequence.current++; clear(); setItems([]); allow(false); setLoading(false); setError(navigator.onLine ? "LOCKED" : "OFFLINE");
    };
    const resume = () => { if (document.hasFocus() && navigator.onLine) void validate(); };
    const reconnect = () => { if (disconnected.current) resume(); };
    window.addEventListener("offline", lock);
    window.addEventListener("online", reconnect);
    window.addEventListener("blur", lock);
    window.addEventListener("focus", resume);
    const timer = authorized ? setTimeout(lock, 120000) : undefined;
    return () => {
      window.removeEventListener("offline", lock);
      window.removeEventListener("online", reconnect);
      window.removeEventListener("blur", lock);
      window.removeEventListener("focus", resume);
      clearTimeout(timer);
    };
  }, [authorized, current, data]);

  /** Limpia los resultados anteriores y solicita el menú actual antes de habilitar la navegación privada. */
  async function validate() {
    clear(); setItems([]); allow(false);
    disconnected.current = !navigator.onLine;
    if (disconnected.current) { sequence.current++; setLoading(false); setError("OFFLINE"); return; }
    const seq = ++sequence.current;
    setLoading(true);
    try {
      const menu = await readWithRecovery(seq, checkAccess);
      if (seq !== sequence.current) return;
      clear(); setItems(menu); setHome(true); setError(""); setLoading(false); allow(true);
    } catch (reason) {
      if (seq === sequence.current) { setLoading(false); setError(String(reason) === "CANCELLED" ? "OFFLINE" : String(reason)); }
    }
  }
  const progress = retry ? "Conexión interrumpida. Reintento en " + retry / 1000 + " s…" : "Validando acceso…";
  if (!authorized) return <main style={{maxWidth: 520, margin: "12vh auto", padding: 24}}>
    <h1>Módulos CLOUD</h1>
    <p role="status">{loading ? progress : errors[error] ?? errors.LOCKED}</p>
    <button disabled={loading} onClick={validate}>Validar sesión</button>
    {error === "SESSION" && <button style={{marginLeft:10}} onClick={()=>void focusPortal().catch(()=>setError("WINDOW"))}>Volver al portal</button>}
    {diagnostics}
  </main>;

  return <div className="business">
    <aside>
      <div className="wordmark">MABS <small>CLOUD</small></div>
      <nav aria-label="Consultas empresariales">
        <button aria-current={home ? "page" : undefined} onClick={() => { sequence.current++; clear(); setError(""); setLoading(false); setHome(true); }}>Operaciones</button>
        {visible.map(([id, name, , category], i) => <div key={id}>
          {visible[i - 1]?.[3] !== category && <h2>{category}</h2>}
          <button aria-current={!home && current === id ? "page" : undefined} onClick={() => load(id)}>{name}</button>
        </div>)}
      </nav>
    </aside>
    <main>
      {home ? <>
        <small>Espacio de trabajo / CLOUD</small>
        <div className="headline"><h1>Operaciones</h1><button className="secondary" disabled={loading} onClick={validate}>Actualizar permisos</button></div>
        <p>Selecciona un formulario para abrirlo en la ventana principal de MABS.</p>
        <details className="cloud-log">
          <summary>Comprobar lecturas CLOUD</summary>
          <p>Revisa todas las vistas. Solicita el primer lote con los permisos de tu sesión y actualiza la copia pública de Productos. No registra ventas ni imprime documentos.</p>
          <button disabled={loading} onClick={verifyModules}>Comprobar {modules.length} módulos</button>
          {loading && <button className="secondary" onClick={()=>{sequence.current++;setLoading(false);}}>Detener</button>}
          <ul aria-live="polite">{checks.map(line=><li key={line}>{line}</li>)}</ul>
        </details>
        <input className="find-operation" type="search" placeholder="Buscar por nombre o grupo" aria-label="Buscar operaciones" value={query} onChange={e => setQuery(e.target.value)} />
        {!items.length && <section>Tu menú no contiene formularios disponibles.</section>}
        {!!items.length && !filtered.length && <p>Sin coincidencias.</p>}
      </> : <div className="headline">
        <div><small>{group} / Consulta CLOUD</small><h1>{title}</h1><p>{description}</p></div>
        <div className="actions">
          {current==="kardex" && data && <button disabled={loading||!matches.length} onClick={()=>printRecord()}>Imprimir lote ({matches.length})</button>}
          {isPublic && links.length>0 && <button className="secondary" onClick={() => load("products", true)}>Copia local</button>}
          <button disabled={loading} onClick={() => load(current)}>{isPublic ? "Actualizar" : "Consultar"}</button>
        </div>
      </div>}
      {!!filtered.length && <div className="operation-list">
        {filtered.map(([category,name,path]) => <button className="operation" disabled={loading} key={path} onClick={() => launch(path)}>
          <small>{category || "MABS"}</small><strong>{name} ↗</strong>
        </button>)}
      </div>}
      {loading && <section role="status"><progress aria-label="Consultando" /><p>{progress}</p></section>}
      {error && <section role="alert"><h2>{error === "SESSION" ? "Sesión requerida" : error === "LOCKED" ? "Vista protegida" : "Consulta no disponible"}</h2>
        <p>{errors[error] ?? "No se pudo completar la lectura."}</p>
      </section>}
      {data && <>
        <div className="meta"><span>{data.cached ? "Copia local · Puede estar desactualizada" : isPublic ? "Catálogo guardado en SQLite" : "Solo lectura · Sesión validada"}</span>
          <time>{new Date(data.timestamp * 1000).toLocaleString("es-CO")}</time></div>
        {(batch > 1 || data.more) && <div className="tools">
          <button className="secondary" disabled={batch === 1} onClick={() => load(current, false, batch-1)}>Lote anterior</button>
          <span>Lote {batch} · Busca en las filas descargadas</span>
          <button className="secondary" disabled={!data.more || batch >= 9999} onClick={() => load(current, false, batch+1)}>Lote siguiente</button>
        </div>}
        {isPublic && <div className="tools">
          <span role="status">{exportStatus || "Exportar resultados filtrados (" + matches.length + ")"}</span>
          <div className="actions">
            <button className="secondary" disabled={exporting || !matches.length} onClick={() => download("xlsx")}>Excel</button>
            <button className="secondary" disabled={exporting || !matches.length} onClick={() => download("pdf")}>PDF</button>
          </div>
        </div>}
        <section className="grid">
          <div className="tools">
            <input type="search" placeholder={isPublic ? "Buscar o escanear y pulsar Intro" : "Buscar en los resultados…"} aria-label={isPublic ? "Buscar producto o escanear SKU o código de barras" : "Buscar en los resultados"} value={query}
              onChange={e => {setExportStatus("");setScan("");setQuery(e.target.value);setPage(0);setDetail(undefined);}}
              onKeyDown={e => {
                if (!isPublic || e.key !== "Enter" || e.nativeEvent.isComposing) return;
                const input = e.currentTarget;
                const hits = exactProduct(data.rows, input.value);
                setDetail(hits.length === 1 ? hits[0] : undefined);
                setScan(hits.length === 1 ? "Producto identificado." : hits.length ? "Código compartido por varios productos. Revisa las filas." : "Sin coincidencia exacta de SKU o código de barras.");
                input.select();
              }}/>
            <span>{matches.length} de {data.rows.length} filas</span>
          </div>
          {scan && <p role="status">{scan}</p>}
          <div className="scroll"><table>
            <thead><tr>{data.columns.map((label,i) => <th key={label} aria-sort={sort.column !== i ? "none" : sort.desc ? "descending" : "ascending"}>
              <button onClick={() => { setSort({column:i,desc:sort.column===i && !sort.desc}); setPage(0); }}>{label} {sort.column===i ? sort.desc ? "↓" : "↑" : "↕"}</button>
            </th>)}</tr></thead>
            <tbody>{matches.slice(page*size, (page+1)*size).map((row,i) =>
              <tr key={i} onClick={() => setDetail(row)}>{row.map((_,j) => <td key={j}>{j === 0 ? <button onClick={() => setDetail(row)}>{formatCell(current, row, j) || "Ver detalle"}</button> : formatCell(current, row, j) || "—"}</td>)}</tr>)}</tbody>
          </table></div>
          {!matches.length && <p className="empty">{data.rows.length ? "No hay coincidencias." : "Sin registros para mostrar."}</p>}
          <footer><span>Página {page+1} de {pages}</span><div className="actions">
            <button className="secondary" disabled={!page} onClick={() => setPage(page-1)}>Anterior</button>
            <button className="secondary" disabled={page+1>=pages} onClick={() => setPage(page+1)}>Siguiente</button>
          </div></footer>
        </section>
        {!isPublic && <small>Resultados de la consulta actual{data.truncated ? " (primeras 5.000 filas)" : ""}. El servidor puede limitar la lista. Los datos privados se ocultan al salir de esta ventana.</small>}
        {detail && <section className="detail"><footer><h2>Detalle</h2><button className="secondary" onClick={() => {sequence.current++;setLoading(false);setDetail(undefined);}}>Cerrar</button></footer>
          <dl>{data.columns.map((key,i) => <div key={key}><dt>{key}</dt><dd>{detail[i] || "—"}</dd></div>)}</dl>
          {current==="dian" && <div className="worksheet">
            {detail[3]==="ACCEPTED" ? <button disabled={loading} onClick={()=>printRecord(detail)}>Abrir PDF para imprimir</button> :
              <p>El PDF se habilita cuando la DIAN acepta la factura.</p>}
          </div>}
          {current==="sales" && detail[5] && <div className="worksheet">
            <p>Copia informativa de la venta. Elige el mismo rollo en Windows. El corte depende del controlador.</p>
            <div className="actions">
              <select aria-label="Rollo de papel" value={roll} onChange={e=>setRoll(e.target.value==="58"?58:80)}>
                <option value="58">58 mm</option><option value="80">80 mm</option>
              </select>
              <button disabled={loading} onClick={()=>printRecord(detail)}>Imprimir copia POS</button>
            </div>
          </div>}
          <CountSheet key={data.rows.indexOf(detail)} id={current} row={detail} />
        </section>}
      </>}
      {diagnostics}
    </main>
  </div>;
}

