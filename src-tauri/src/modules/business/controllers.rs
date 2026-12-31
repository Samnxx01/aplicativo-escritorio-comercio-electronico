//! Comandos de Tauri. Vinculan cada consulta con la ventana local y la sesión del portal.
use super::{
    models::{Module, Table},
    operations,
    repository::DesktopRepository,
    services,
};
use crate::{infrastructure::http::ApiBase, modules::navigation::services::local_page};
use reqwest::{Url, header::HeaderValue};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Comprueba la autorización y la continuidad de la sesión antes de mostrar los módulos.
pub(super) async fn check(app: &tauri::AppHandle) -> Result<(), &'static str> {
    let (repo, main, url) = context(app)?;
    services::authorize(&repo).await?;
    verify(&repo, &main, url).await?;
    Ok(())
}

/// Crea o enfoca la ventana privada tras validar el acceso. Si falla, descarta cualquier ventana anterior.
pub async fn open(app: tauri::AppHandle, item: tauri::menu::MenuItem<tauri::Wry>) {
    let _ = item.set_enabled(false);
    let _ = item.set_text("Validando sesión…");
    let result = check(&app).await;
    let _ = item.set_enabled(true);
    let _ = item.set_text("Módulos CLOUD");
    if result.is_err() {
        super::admin_menu::revoke(&app);
        return;
    }
    if let Some(w) = app.get_webview_window("business") {
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    let result = WebviewWindowBuilder::new(&app, "business", WebviewUrl::App("index.html".into()))
        .title("MABS · Módulos CLOUD")
        .inner_size(1180., 760.)
        .min_inner_size(720., 500.)
        .on_navigation(local_page)
        .build();
    if result.is_err() {
        eprintln!("No se pudo abrir la ventana de consultas");
    }
}

/// Recupera las cookies de sesión correspondientes al destino desde la ventana de confianza.
/// El encabezado se marca como sensible para evitar que el diagnóstico muestre su contenido.
fn session(main: &WebviewWindow, url: Url) -> Result<HeaderValue, &'static str> {
    if main
        .url()
        .map_err(|_| "SESSION")?
        .origin()
        .ascii_serialization()
        != crate::infrastructure::env::FRONTEND_URL
    {
        return Err("SESSION");
    }
    let mut parts = std::collections::BTreeMap::new();
    for cookie in main.cookies_for_url(url).map_err(|_| "SESSION")? {
        let name = cookie.name();
        if !cookie.http_only().unwrap_or(false) || !cookie.secure().unwrap_or(false) {
            continue;
        }
        if name == "mabs_sess"
            || name
                .strip_prefix("mabs_sess_")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            if parts
                .insert(name.to_owned(), cookie.value().to_owned())
                .is_some()
            {
                return Err("SESSION");
            }
        }
    }
    if !parts.contains_key("mabs_sess") {
        return Err("SESSION");
    }
    let mut header = HeaderValue::from_str(
        &parts
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; "),
    )
    .map_err(|_| "SESSION")?;
    header.set_sensitive(true);
    Ok(header)
}

/// Devuelve las rutas admitidas y los módulos sin lectura confirmada. Rechaza llamadas desde ventanas ajenas.
#[tauri::command]
pub async fn business_access(
    window: WebviewWindow,
) -> Result<operations::AccessReport, &'static str> {
    if window.label() != "business" || !local_page(&window.url().map_err(|_| "FORBIDDEN")?) {
        return Err("FORBIDDEN");
    }
    let (repo, main, url) = context(window.app_handle())?;
    let menu = operations::access_report(&repo).await?;
    verify(&repo, &main, url).await?;
    Ok(menu)
}

/// Vuelve a consultar el menú y abre únicamente una ruta aún autorizada en la ventana principal.
#[tauri::command]
pub async fn open_operation(window: WebviewWindow, path: String) -> Result<(), &'static str> {
    let main = window
        .app_handle()
        .get_webview_window("main")
        .ok_or("SESSION")?;
    let menu = business_access(window).await?;
    let url = operations::resolve(&menu.items, &path)?;
    main.navigate(url).map_err(|_| "NETWORK")?;
    let _ = main.unminimize();
    main.set_focus().map_err(|_| "NETWORK")
}

/// Recibe un módulo, una página y la opción de copia local. Devuelve solo columnas proyectadas.
/// Antes de entregar datos comprueba que la sesión utilizada siga vigente.
#[tauri::command]
pub async fn business_query(
    window: WebviewWindow,
    module: Module,
    offline: bool,
    page: u16,
) -> Result<Table, &'static str> {
    if window.label() != "business" || !local_page(&window.url().map_err(|_| "FORBIDDEN")?) {
        return Err("FORBIDDEN");
    }
    let (repo, main, url) = context(window.app_handle())?;
    let result = services::query(&repo, module, offline, page).await?;
    verify(&repo, &main, url).await?;
    Ok(result)
}

/// Contrasta la cookie original o vuelve a validar la identidad web después de una operación asíncrona.
async fn verify(
    repo: &DesktopRepository,
    main: &WebviewWindow,
    url: Url,
) -> Result<(), &'static str> {
    super::admin_menu::require_private(main)?;
    if let Some(portal) = &repo.portal {
        return portal.verify().await;
    }
    if Some(session(main, url)?) != repo.session {
        return Err("SESSION");
    }
    Ok(())
}

/// Prepara un repositorio por operación. Busca primero la cookie del proxy y después la de la API directa.
/// Si no están disponibles, las lecturas privadas se delegan al portal en su propio origen.
fn context(
    app: &tauri::AppHandle,
) -> Result<(DesktopRepository, WebviewWindow, Url), &'static str> {
    let path = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "STORAGE")?
        .join("public.sqlite3");
    let mut repo = DesktopRepository {
        api: ApiBase::cloud()?,
        portal: None,
        database: path,
        session: None,
    };
    let main = app.get_webview_window("main").ok_or("SESSION")?;
    super::admin_menu::require_private(&main)?;
    let api_url = repo.session_url()?;
    let proxy = ApiBase::qa_proxy()?;
    let proxy_url = proxy.endpoint(&["registro", "sesion", "actual"])?;
    let (url, cookie) = if let Ok(cookie) = session(&main, proxy_url.clone()) {
        repo.api = proxy;
        (proxy_url, cookie)
    } else if let Ok(cookie) = session(&main, api_url.clone()) {
        (api_url, cookie)
    } else {
        repo.api = proxy;
        repo.portal = Some(super::portal::Portal::new(main.clone()));
        return Ok((repo, main, proxy_url));
    };
    repo.session = Some(cookie);
    Ok((repo, main, url))
}

/// Solicita una copia de una venta existente identificada por página, factura, fecha y número.
#[tauri::command]
pub async fn sale_ticket(
    window: WebviewWindow,
    page: u16,
    invoice: String,
    date: String,
    number: String,
) -> Result<super::ticket::Ticket, &'static str> {
    if window.label() != "business" || !local_page(&window.url().map_err(|_| "FORBIDDEN")?) {
        return Err("FORBIDDEN");
    }
    let (repo, main, url) = context(window.app_handle())?;
    let ticket = super::ticket::read(&repo, page, &invoice, &date, &number).await?;
    verify(&repo, &main, url).await?;
    Ok(ticket)
}

/// Devuelve el foco al portal para que el usuario pueda iniciar sesión.
#[tauri::command]
pub async fn focus_portal(window: WebviewWindow) -> Result<(), &'static str> {
    if window.label() != "business" || !local_page(&window.url().map_err(|_| "FORBIDDEN")?) {
        return Err("FORBIDDEN");
    }
    let main = window
        .app_handle()
        .get_webview_window("main")
        .ok_or("SESSION")?;
    main.unminimize().map_err(|_| "WINDOW")?;
    main.set_focus().map_err(|_| "WINDOW")
}

/// Busca una factura aceptada e inequívoca en el lote y construye la ruta de su representación gráfica.
fn invoice_url(
    body: &serde_json::Value,
    selection: Option<(&str, &str)>,
) -> Result<Url, &'static str> {
    let Some(rows) = body["data"].as_array().filter(|_| body["ok"] == true) else {
        return Err("FORMAT");
    };
    let mut candidates = rows.iter().filter(|r| {
        r["transmission"]["status"] == "ACCEPTED"
            && selection.is_none_or(|(number, date)| {
                !number.is_empty()
                    && !date.is_empty()
                    && r["invoiceNumber"] == number
                    && r["issueDate"] == date
            })
    });
    let row = candidates.next().ok_or("NOT_ACCEPTED")?;
    if selection.is_some() && candidates.next().is_some() {
        return Err("STALE");
    }
    let id = row["iud"]
        .as_str()
        .or_else(|| row["_id"].as_str())
        .ok_or("FORMAT")?;
    if id.is_empty()
        || id.len() > 160
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
    {
        return Err("FORMAT");
    }
    ApiBase::qa_proxy()?.endpoint(&["invoices", id, "representacion-grafica"])
}

/// Revalida acceso a DIAN y obtiene el PDF mediante la sesión del portal.
async fn prepare_invoice(
    repo: &DesktopRepository,
    page: u16,
    selection: Option<(&str, &str)>,
) -> Result<(), &'static str> {
    use super::interfaces::Repository;
    if !(1..=9999).contains(&page) {
        return Err("PAGE");
    }
    let menu = operations::menu(repo).await?;
    operations::require_module(&menu, Module::Dian)?;
    let body = repo.get(&services::spec(Module::Dian), Some(page)).await?;
    let url = invoice_url(&body, selection)?;
    let portal = repo.portal.as_ref().ok_or("ORIGIN")?;
    if portal.get(&url).await?["pdf"] != true {
        return Err("FORMAT");
    }
    portal.verify().await
}

/// Abre la representación gráfica de una factura existente. La impresión se decide en el visor.
#[tauri::command]
pub async fn invoice_preview(
    window: WebviewWindow,
    page: u16,
    number: String,
    date: String,
) -> Result<(), &'static str> {
    if window.label() != "business" || !local_page(&window.url().map_err(|_| "FORBIDDEN")?) {
        return Err("FORBIDDEN");
    }
    let (mut repo, main, _) = context(window.app_handle())?;
    repo.portal = Some(super::portal::Portal::new(main.clone()));
    repo.api = ApiBase::qa_proxy()?;
    repo.session = None;
    prepare_invoice(&repo, page, Some((&number, &date))).await?;
    super::admin_menu::require_private(&main)?;
    repo.portal.as_ref().ok_or("SESSION")?.show_document().await
}

/// Diagnóstico de desarrollo para --check-cloud. Consulta el primer lote por módulo y registra estados sin volcar las filas.
/// La opción --preview-dian permite abrir el documento temporal.
#[cfg(debug_assertions)]
pub async fn check_cloud(app: &tauri::AppHandle) {
    use super::interfaces::Repository;
    use Module::*;
    use tokio::time::{Duration, sleep};
    // El arranque es público. Dar tiempo al operador para iniciar sesión y entrar al panel.
    for _ in 0..240 {
        if app.get_webview_window("main").is_some_and(|main| {
            super::admin_menu::require_private(&main).is_ok() && main.menu().is_some()
        }) {
            break;
        }
        sleep(Duration::from_millis(500)).await;
    }
    let Ok((repo, main, url)) = context(app) else {
        println!("CLOUD context unavailable");
        return;
    };
    println!(
        "CLOUD transport {}",
        if repo.portal.is_some() {
            "portal"
        } else {
            "cookie"
        }
    );
    let result = repo
        .get(
            &super::models::Spec {
                route: "registro/sesion/actual",
                columns: &[],
            },
            None,
        )
        .await;
    match result {
        Err(e) => {
            println!("CLOUD session request {e}");
            return;
        }
        Ok(body) => println!(
            "CLOUD session ok={} active={} id={} scope={}",
            body["ok"] == true,
            body["usuario"]["estado"] == true,
            body["usuario"]["id"].is_string(),
            [
                "tenantSuperAdminId",
                "tenantGlobalId",
                "tenantCorporativoId"
            ]
            .iter()
            .any(|k| body["usuario"][k].is_string())
        ),
    }
    let report = match operations::access_report(&repo).await {
        Ok(menu) => menu,
        Err(code) => {
            println!("CLOUD menu {code}");
            return;
        }
    };
    if verify(&repo, &main, url).await.is_err() {
        println!("CLOUD SESSION");
        return;
    }
    let menu = report.items;
    println!("CLOUD routes {}", menu.len());
    for module in [
        Products, Users, Inventory, Kardex, Warehouses, Purchases, Sales, Pos, Cash, Clients,
        Suppliers, Accounting, Dian, Reports,
    ] {
        if report.unconfirmed.contains(&module) {
            println!("CLOUD {module:?} READ_UNCONFIRMED");
            continue;
        }
        let Ok((repo, main, url)) = context(app) else {
            println!("CLOUD SESSION");
            break;
        };
        if verify(&repo, &main, url.clone()).await.is_err() {
            println!("CLOUD SESSION");
            break;
        }
        if module == Dian && operations::require_module(&menu, module).is_ok() {
            let pdf = prepare_invoice(&repo, 1, None).await;
            println!("CLOUD invoice {pdf:?}");
            if pdf.is_ok() && std::env::args().any(|a| a == "--preview-dian") {
                if let Some(portal) = &repo.portal {
                    let result = portal.show_document().await;
                    println!("CLOUD preview {result:?}");
                    sleep(Duration::from_secs(4)).await;
                    let loaded = app.webview_windows().iter().any(|(key, w)| {
                        key.starts_with("document-")
                            && w.url().is_ok_and(|url| url.scheme() == "blob")
                    });
                    println!("CLOUD preview window={loaded}");
                }
            }
        }
        let result = services::query(&repo, module, false, 1).await;
        if verify(&repo, &main, url).await.is_err() {
            println!("CLOUD SESSION");
            break;
        }
        match result {
            Ok(t) => println!(
                "CLOUD {module:?} {}",
                if t.rows.is_empty() { "EMPTY" } else { "OK" }
            ),
            Err(code) => {
                println!("CLOUD {module:?} {code}");
                if matches!(code, "SESSION" | "RATE_LIMIT") {
                    break;
                }
            }
        }
    }
}

#[test]
fn only_identified_accepted_invoice_may_be_previewed() {
    use serde_json::json;
    let record = json!({"invoiceNumber":"QA1","issueDate":"2026-12-01","transmission":{"status":"ACCEPTED"},"iud":"abc-123"});
    let mut body = json!({"ok":true,"data":[record]});
    let selected = Some(("QA1", "2026-12-01"));
    assert_eq!(
        invoice_url(&body, selected).unwrap().path(),
        "/api/invoices/abc-123/representacion-grafica"
    );
    assert!(invoice_url(&body, Some(("QA2", "2026-12-01"))).is_err());
    body["data"][0]["transmission"]["status"] = json!("PENDING");
    assert!(invoice_url(&body, selected).is_err());
    body["data"] = json!([record, record]);
    assert!(invoice_url(&body, selected).is_err());
    body["data"] = json!([record]);
    body["data"][0]["iud"] = json!("../outside");
    assert!(invoice_url(&body, selected).is_err());
}
