//! Relaciona el menú personal y las vistas del portal con los identificadores de consultas nativas.
use super::{interfaces::Repository, models::Module, services};
use crate::modules::navigation::services::FRONTEND;
use reqwest::Url;
use serde_json::Value;

/// Formulario navegable del menú. El nombre es descriptivo y el componente determina la asociación.
#[derive(serde::Serialize, Debug)]
pub struct Operation {
    name: String,
    group: String,
    component: String,
    path: String,
}

/// Convierte una ruta interna estática en URL y rechaza cambios de origen o normalizaciones ambiguas.
fn target(path: &str) -> Option<Url> {
    if !path.starts_with('/')
        || path.starts_with("//")
        || path.len() > 512
        || !path
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/_-.".contains(&c))
        || path.split('/').any(|part| matches!(part, "." | ".."))
        || matches!(path.split('/').nth(1), Some("api" | "public" | ""))
    {
        return None;
    }
    let url = Url::parse(FRONTEND).ok()?.join(path).ok()?;
    (url.path() == path && url.origin().ascii_serialization() == FRONTEND).then_some(url)
}

/// Recorre los hijos visibles en orden y conserva una entrada por ruta con nombre y componente.
pub(super) fn flatten(body: &Value) -> Result<Vec<Operation>, &'static str> {
    if body["success"] != true {
        return Err("DENIED");
    }
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut pending: Vec<_> = body["menu"]
        .as_array()
        .ok_or("FORMAT")?
        .iter()
        .rev()
        .map(|r| (r, ""))
        .collect();
    while let Some((row, group)) = pending.pop() {
        if row["estadoRuta"] == false || row["mostrarEnSidebar"] == false {
            continue;
        }
        let name = row["name"]
            .as_str()
            .or_else(|| row["label"].as_str())
            .unwrap_or("")
            .trim();
        if let Some(children) = row["children"].as_array() {
            let parent = if group.is_empty() { name } else { group };
            pending.extend(children.iter().rev().map(|r| (r, parent)));
        }
        let raw = row["path"].as_str().unwrap_or("").trim();
        let path = if raw.starts_with('/') {
            raw.to_owned()
        } else {
            format!("/{raw}")
        };
        let component = row["component"].as_str().unwrap_or("").trim();
        if !name.is_empty()
            && !component.is_empty()
            && target(&path).is_some()
            && seen.insert(path.clone())
        {
            out.push(Operation {
                name: name.into(),
                group: group.into(),
                component: component.into(),
                path,
            });
        }
    }
    Ok(out)
}

/// Comprueba el componente contra los alias compartidos con React, ignorando extensiones de código admitidas.
pub(super) fn require_module(items: &[Operation], module: Module) -> Result<(), &'static str> {
    type Map = std::collections::HashMap<String, Vec<String>>;
    static MAP: std::sync::OnceLock<Option<Map>> = std::sync::OnceLock::new();
    let mapping = MAP
        .get_or_init(|| {
            serde_json::from_str(include_str!(
                "../../../../src/modules/business/components.json"
            ))
            .ok()
        })
        .as_ref()
        .ok_or("CONFIG")?;
    let key = serde_json::to_value(module).map_err(|_| "CONFIG")?;
    let names = mapping.get(key.as_str().ok_or("CONFIG")?).ok_or("CONFIG")?;
    for item in items {
        let name = match item.component.rsplit_once('.') {
            Some((base, ext))
                if matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "tsx" | "jsx" | "js" | "ts"
                ) =>
            {
                base
            }
            _ => &item.component,
        };
        if names.iter().any(|candidate| candidate == name) {
            return Ok(());
        }
    }
    Err("DENIED")
}

/// Devuelve solo las rutas utilizables para navegación o generación de comprobantes.
pub async fn menu(repo: &impl Repository) -> Result<Vec<Operation>, &'static str> {
    Ok(access_report(repo).await?.items)
}

/// Separa formularios disponibles de módulos sin GET confirmado. No expone las rutas descartadas.
#[derive(serde::Serialize)]
pub struct AccessReport {
    pub items: Vec<Operation>,
    pub unconfirmed: Vec<Module>,
}

/// Valida la sesión y calcula las operaciones a partir del menú de esa cuenta.
pub async fn access_report(repo: &impl Repository) -> Result<AccessReport, &'static str> {
    services::authorize(repo).await?;
    let sidebar = repo.get(&services::spec(Module::Users), None).await?;
    evaluate_routes(repo, &sidebar, None).await
}

/// Combina identificador y ruta para evitar asociar vistas por coincidencias de nombre.
fn route_key(row: &Value) -> Option<(String, String)> {
    let id = row["_id"].as_str().or_else(|| row["iud"].as_str())?.trim();
    let path = row["path"].as_str()?.trim();
    if id.is_empty() || path.is_empty() {
        return None;
    }
    Some((id.to_owned(), path.to_owned()))
}

/// Completa componentes ausentes del menú personal usando coincidencias exactas del árbol administrativo.
/// El árbol no añade entradas y una clave duplicada invalida la respuesta.
fn supplement(sidebar: &Value, tree: &Value) -> Result<Vec<Operation>, &'static str> {
    if tree["success"] != true {
        return Err("DENIED");
    }
    let mut index = std::collections::HashMap::new();
    let mut stack: Vec<_> = tree["data"].as_array().ok_or("FORMAT")?.iter().collect();
    while let Some(node) = stack.pop() {
        if node["estadoRuta"] == false {
            continue;
        }
        if let Some(children) = node["children"].as_array() {
            stack.extend(children)
        }
        if let Some(key) = route_key(node) {
            if index.insert(key, node["component"].clone()).is_some() {
                return Err("FORMAT");
            }
        }
    }
    let mut joined = sidebar.clone();
    let mut stack: Vec<_> = joined["menu"]
        .as_array_mut()
        .ok_or("FORMAT")?
        .iter_mut()
        .collect();
    while let Some(node) = stack.pop() {
        if !node.is_object() {
            continue;
        }
        if node["component"].as_str().unwrap_or("").trim().is_empty() {
            if let Some(component) = route_key(node).and_then(|key| index.get(&key)) {
                node["component"] = component.clone()
            }
        }
        if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
            stack.extend(children)
        }
    }
    flatten(&joined)
}

/// Acepta GET únicamente si el servidor confirma una sola vista registrada y devuelve la misma ruta.
fn grants_read(body: &Value, path: &str) -> bool {
    let data = &body["data"];
    body["success"] == true
        && data["sinVistaRegistrada"] == false
        && data["paths"]
            .as_array()
            .is_some_and(|p| p.len() == 1 && p[0] == path)
        && data["metodos"]
            .as_array()
            .is_some_and(|m| m.iter().any(|v| v == "GET"))
}

/// Detecta entradas visibles identificables que necesitan consultar el árbol de componentes.
fn needs_components(sidebar: &Value) -> bool {
    let mut stack: Vec<_> = sidebar["menu"].as_array().into_iter().flatten().collect();
    while let Some(row) = stack.pop() {
        if row["estadoRuta"] == false || row["mostrarEnSidebar"] == false {
            continue;
        }
        if route_key(row).is_some() && row["component"].as_str().unwrap_or("").trim().is_empty() {
            return true;
        }
        if let Some(children) = row["children"].as_array() {
            stack.extend(children);
        }
    }
    false
}

#[test]
fn partial_sidebar_preserves_existing_components() {
    let sidebar = serde_json::json!({"success":true,"menu":[{"_id":"1","name":"A","component":"Inventario","path":"/a"},{"iud":"2","name":"B","path":"/b"}]});
    assert!(needs_components(&sidebar));
    let tree = serde_json::json!({"success":true,"data":[{"_id":"1","path":"/a","component":"Proveedores"},{"_id":"2","path":"/b","component":"Kardex"}]});
    let items = supplement(&sidebar, &tree).unwrap();
    assert_eq!(items[0].component, "Inventario");
    assert_eq!(items[1].component, "Kardex");
}

/// Aplica las restricciones de la vista antes de acceder al recurso. Una negativa explícita bloquea la consulta.
/// Con menú no vacío y sin vista asociada, la API decide la lectura en línea. La copia local exige una vista autorizada.
pub async fn check_read(
    repo: &impl Repository,
    sidebar: &Value,
    module: Module,
    offline: bool,
) -> Result<(), &'static str> {
    let access = evaluate_routes(repo, sidebar, Some(module)).await?;
    if access.unconfirmed.contains(&module) {
        return Err("DENIED");
    }
    if offline
        || sidebar["menu"]
            .as_array()
            .is_none_or(|entries| entries.is_empty())
    {
        return require_module(&access.items, module);
    }
    Ok(())
}

/// Evalúa una ruta por petición para evitar mezclar permisos de vistas distintas.
/// Con un módulo solicitado, se detiene al encontrar una vista autorizada para ese módulo.
async fn evaluate_routes(
    repo: &impl Repository,
    sidebar: &Value,
    requested: Option<Module>,
) -> Result<AccessReport, &'static str> {
    let mut candidates = flatten(sidebar)?;
    if needs_components(sidebar) {
        let tree = repo
            .get(
                &super::models::Spec {
                    route: "seguridad/rutas/listarRutas/arbol/admin",
                    columns: &[],
                },
                None,
            )
            .await?;
        candidates = supplement(sidebar, &tree)?;
    }
    let mut allowed = Vec::new();
    let mut rejected = Vec::new();
    for item in candidates {
        if let Some(module) = requested {
            if require_module(std::slice::from_ref(&item), module).is_err() {
                continue;
            }
        }
        if !known(&item) {
            allowed.push(item);
            continue;
        }
        match repo.actions(&item.path).await {
            Ok(body) if grants_read(&body, &item.path) => allowed.push(item),
            Ok(_) | Err("DENIED") => rejected.push(item),
            Err(e) => return Err(e),
        }
        if requested.is_some() && !allowed.is_empty() {
            break;
        }
    }
    Ok(report(allowed, &rejected))
}

/// Omite del diagnóstico de rechazo los módulos que tienen otra vista autorizada.
fn report(items: Vec<Operation>, rejected: &[Operation]) -> AccessReport {
    let unconfirmed = all_modules()
        .into_iter()
        .filter(|&m| require_module(rejected, m).is_ok() && require_module(&items, m).is_err())
        .collect();
    AccessReport { items, unconfirmed }
}

/// Enumera las consultas que participan en la evaluación de permisos.
fn all_modules() -> [Module; 14] {
    use Module::*;
    [
        Products, Users, Inventory, Kardex, Warehouses, Purchases, Sales, Pos, Cash, Clients,
        Suppliers, Accounting, Dian, Reports,
    ]
}
/// Distingue los formularios asociados a consultas nativas de las demás rutas web.
fn known(item: &Operation) -> bool {
    all_modules()
        .into_iter()
        .any(|m| require_module(std::slice::from_ref(item), m).is_ok())
}
#[test]
fn jwt_actions_require_exact_registered_view_and_get() {
    let mut value = serde_json::json!({"success":true,"data":{"paths":["/admin/kardex"],"metodos":["GET"],"sinVistaRegistrada":false}});
    assert!(grants_read(&value, "/admin/kardex"));
    assert!(!grants_read(&value, "/admin/pos"));
    value["data"]["sinVistaRegistrada"] = serde_json::json!(true);
    assert!(!grants_read(&value, "/admin/kardex"));
    value["data"]["sinVistaRegistrada"] = serde_json::json!(false);
    value["data"]["metodos"] = serde_json::json!(["POST"]);
    assert!(!grants_read(&value, "/admin/kardex"));
}

#[test]
fn catalog_can_only_supply_missing_component_of_authorized_route() {
    let sidebar = serde_json::json!({"success":true,"menu":[{"iud":"a","name":"Ventas","path":"/ventas"},{"_id":"b","name":"Otra","path":"/otra"}]});
    let tree = serde_json::json!({"success":true,"data":[{"_id":"a","path":"/ventas","component":"DashboardVenta"},{"_id":"b","path":"/distinta","component":"Productos"},{"_id":"c","path":"/otra","component":"UsuariosTenant"}]});
    let items = supplement(&sidebar, &tree).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].path, "/ventas");
}

/// Exige que la ruta solicitada siga en el menú vigente antes de construir el destino.
pub fn resolve(items: &[Operation], path: &str) -> Result<Url, &'static str> {
    items
        .iter()
        .find(|item| item.path == path)
        .and_then(|item| target(&item.path))
        .ok_or("DENIED")
}

#[test]
fn only_current_menu_routes_can_open() {
    let items = flatten(
        &serde_json::json!({"success":true,"menu":[{"name":"Ventas","children":[
    {"name":"POS","component":"PosMostrador","path":"admin/pos"},
    {"name":"Otra","component":"Otra","path":"/admin/otra","estadoRuta":false},
    {"name":"Grupo","path":"/admin/grupo"}]}]}),
    )
    .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].group, "Ventas");
    assert_eq!(
        resolve(&items, "/admin/pos").unwrap().host_str(),
        Url::parse(FRONTEND).unwrap().host_str()
    );
    assert!(resolve(&items, "/admin/otra").is_err());
    assert!(resolve(&[], "/admin/pos").is_err());
}
#[test]
fn reject_external_and_ambiguous_paths() {
    for p in [
        "//other",
        "https://other",
        "/a/../b",
        "/a%2fb",
        "/a?next=x",
        "/api/login",
        "/public/render/home",
        "/a#b",
        "/a/:id",
    ] {
        assert!(target(p).is_none());
    }
}

#[test]
fn kardex_supports_qa_router_aliases_only_on_matching_component() {
    for component in [
        "KardexInventario",
        "InventarioKardex.tsx",
        "InventarioMovimientosTab",
        "Otro",
    ] {
        let items=flatten(&serde_json::json!({"success":true,"menu":[{"name":"KardexInventario","component":component,"path":"/admin/test"}]})).unwrap();
        assert_eq!(
            require_module(&items, Module::Kardex).is_ok(),
            component != "Otro"
        );
    }
}

#[test]
fn report_never_exposes_rejected_paths_or_masks_an_allowed_alternative() {
    let make = |path: &str| {
        flatten(&serde_json::json!({"success":true,"menu":[{"name":"Movimientos","component":"InventarioMovimientosTab","path":path}]})).unwrap()
    };
    let denied = make("/admin/restricted");
    let result = report(vec![], &denied);
    assert_eq!(result.unconfirmed, vec![Module::Kardex]);
    assert!(
        !serde_json::to_string(&result)
            .unwrap()
            .contains("restricted")
    );
    assert!(
        report(make("/admin/allowed"), &denied)
            .unconfirmed
            .is_empty()
    );
}
