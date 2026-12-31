// Rust ejecuta esta función dentro del portal. La sesión permanece en su origen.
// key separa operaciones concurrentes y frontend procede del entorno validado.
(key, endpoint, frontend) => {
  if (location.origin !== frontend) return false;
  const current = () => localStorage.getItem("mabs_sesion") === "1" ? "cookie" : localStorage.getItem("token") || "cookie";
  const token = current();
  const cookie = token === "cookie";
  if (!window[key]) {
    let result = null, scope = null, documentUrl = null;
    let changed = false;
    const sessionChanged = event => {
      if (!event.key || ["token","mabs_sesion"].includes(event.key)) changed = true;
    };
    window.addEventListener("storage",sessionChanged);
    // Este límite limpia el puente abandonado. No modifica la vigencia del JWT.
    const timer = setTimeout(() => window[key]?.close(), 45000);
    window[key] = {
      valid: () => !changed && token === current(),
      take: () => { const value = result; result = null; return value; },
      show: () => {
        if (!documentUrl || changed || token !== current()) return false;
        const url = documentUrl;
        if (!window.open(url,"_blank","width=920,height=720")) return false;
        documentUrl = null;
        setTimeout(() => URL.revokeObjectURL(url), 120000);
        return true;
      },
      close: () => { if (documentUrl) URL.revokeObjectURL(documentUrl); clearTimeout(timer); window.removeEventListener("storage",sessionChanged); delete window[key]; },
      read: async path => {
        try {
          const url = new URL(path, location.origin);
          if (url.origin !== location.origin || !url.pathname.startsWith("/api/") || token !== current()) {
            result = {error:"SESSION"}; return;
          }
          const response = await fetch(url, {method:"GET",redirect:"error",credentials:cookie?"same-origin":"omit",
            cache:"no-store",signal:AbortSignal.timeout(10000),
            headers:cookie?{"x-auth-mode":"cookie"}:{Authorization:"Bearer "+token,metasploit:token}});
          if (!response.ok) {
            const status = response.status;
            result = {error:status===401?"SESSION":status===403?"DENIED":status===429?"RATE_LIMIT":
              [502,503,504].includes(status) && !response.headers.has("Retry-After")?"UNAVAILABLE":"HTTP"};
            return;
          }
          const reader = response.body.getReader();
          const pdf = /^\/api\/invoices\/[a-zA-Z0-9_-]+\/representacion-grafica$/.test(url.pathname);
          if (pdf && response.headers.get("content-type")?.split(";")[0] !== "application/pdf") {
            result={error:"FORMAT"}; return;
          }
          const chunks = [];
          const decoder = new TextDecoder();
          let size = 0, text = "";
          for (;;) {
            const {done,value} = await reader.read();
            if (done) break;
            size += value.byteLength;
            if (size > 4194304) {result={error:"LIMIT"}; await reader.cancel(); return;}
            if (pdf) chunks.push(value); else text += decoder.decode(value,{stream:true});
          }
          if (pdf) {
            const file = new Blob(chunks,{type:"application/pdf"});
            if (await file.slice(0,5).text() !== "%PDF-" || !(await file.slice(-1024).text()).includes("%%EOF")) {
              result={error:"FORMAT"};return;
            }
            if(changed || token !== current() || !window[key]) { result={error:"SESSION"};return; }
            // El PDF queda en el navegador. Rust recibe solo la confirmación de disponibilidad.
            documentUrl = URL.createObjectURL(file);
            result={body:{pdf:true}};return;
          }
          const body = JSON.parse(text+decoder.decode());
          if (url.pathname === "/api/registro/sesion/actual") {
            const u = body.usuario;
            // Si cambian la cuenta, el ámbito o el rol se descarta el resultado pendiente.
            const identity = JSON.stringify([u?.id,u?.tenantSuperAdminId,u?.tenantGlobalId,u?.tenantCorporativoId,u?.rolId,
              u?.rolInfo?.id,u?.rolInfo?.fuente,u?.auth?.tenantScope?.rol?.fuente]);
            if (scope !== null && (scope !== identity || !u?.estado || body.ok!==true || body.sesion?.herenciaTenantCancelada)) changed=true;
            scope = identity;
          }
          result = !changed && token === current() ? {body} : {error:"SESSION"};
        } catch (error) { result = {error:error instanceof SyntaxError?"FORMAT":"NETWORK"}; }
      }
    };
  }
  if (!window[key].valid()) return false;
  void window[key].read(endpoint);
  return true;
}
