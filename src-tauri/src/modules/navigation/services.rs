//! Reglas de navegación local y pública. El catálogo determina la página inicial.
use super::{
    interfaces::RouteRepository,
    models::{Catalog, Link, Row},
};
use std::collections::HashSet;

/// Lee el catálogo y devuelve enlaces válidos y ordenados.
pub async fn load(repo: impl RouteRepository) -> Result<Vec<Link>, &'static str> {
    visible(repo.public_catalog().await?)
}

/// Descarta filas mal formadas, rutas inactivas o ambiguas y duplicados por ruta.
fn visible(catalog: Catalog) -> Result<Vec<Link>, &'static str> {
    if !catalog.success {
        return Err("CATALOG");
    }
    let mut rows: Vec<Row> = catalog
        .data
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();
    rows.sort_by_key(|r| r.order.unwrap_or_default());
    let mut paths = HashSet::new();
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let codes = &r.access_type_codes;
            let hybrid = codes
                .iter()
                .any(|c| matches!(c.as_str(), "PRIVATE" | "ADMIN" | "AUTH"));
            if !r.estado_ruta
                || !r.mostrar_en_navbar_publico
                || !codes.iter().any(|c| c == "PUBLIC")
                || (r.mostrar_en_sidebar == Some(true) && !hybrid)
            {
                return None;
            }
            let path = r.path.trim();
            if r.name.trim().is_empty()
                || !path.starts_with('/')
                || path.starts_with("//")
                || path.contains(['\\', '#', '?'])
                || path.chars().any(char::is_control)
                || !paths.insert(path.to_owned())
            {
                return None;
            }
            Some(Link {
                name: r.name,
                path: path.to_owned(),
            })
        })
        .collect())
}

#[test]
fn only_visible_public_links_are_returned() {
    use serde_json::json;
    let row = |path: &str, code: &str, active: bool| json!({"name":"Test","path":path,"accessTypeCodes":[code],"estadoRuta":active,"mostrarEnNavbarPublico":true});
    let result = visible(Catalog {
        success: true,
        data: vec![
            row("/a", "PUBLIC", true),
            row("/a", "PUBLIC", true),
            row("/b", "PRIVATE", true),
            row("/c", "PUBLIC", false),
            row("//host", "PUBLIC", true),
        ],
    })
    .unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].path, "/a");
}

pub(crate) use crate::infrastructure::env::FRONTEND_URL as FRONTEND;

/// Reconoce los orígenes usados para servir la interfaz local de Tauri.
pub fn local_page(url: &reqwest::Url) -> bool {
    let origin = url.origin().ascii_serialization();
    origin == "http://tauri.localhost"
        || origin == "tauri://localhost"
        || (cfg!(debug_assertions) && origin == "http://localhost:1420")
}

/// Admite páginas locales o el origen exacto configurado para el portal.
pub fn allowed_page(url: &reqwest::Url) -> bool {
    url.username().is_empty()
        && url.password().is_none()
        && (local_page(url) || url.origin().ascii_serialization() == FRONTEND)
}

/// Resuelve el inicio y confirma que el portal responde antes de devolver la URL.
pub async fn home_url(repo: impl RouteRepository) -> Result<reqwest::Url, &'static str> {
    let url = resolve_home(visible(repo.public_catalog().await?)?)?;
    repo.check_portal(&url).await?;
    Ok(url)
}

/// Prefiere la ruta pública de inicio y rechaza destinos fuera del espacio de renderizado público.
fn resolve_home(links: Vec<Link>) -> Result<reqwest::Url, &'static str> {
    let path = links
        .iter()
        .map(|link| link.path.as_str())
        .filter(|path| {
            path.strip_prefix("/public/render/").is_some_and(|s| {
                !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            })
        })
        .min_by_key(|path| *path != "/public/render/home")
        .ok_or("NO_HOME")?;
    reqwest::Url::parse(FRONTEND)
        .and_then(|base| base.join(path))
        .map_err(|_| "CONFIG")
}

#[test]
fn prefer_home_and_reject_external_or_private_paths() {
    let link = |path: &str| Link {
        name: "MABS".into(),
        path: path.into(),
    };
    assert_eq!(
        resolve_home(vec![
            link("/public/render/productos"),
            link("/public/render/home")
        ])
        .unwrap()
        .as_str(),
        format!("{FRONTEND}/public/render/home")
    );
    for path in [
        "//otro.invalid",
        "/admin/panel",
        "/public/render/..",
        "/public/render/%2f",
        "/public/render/",
    ] {
        assert!(resolve_home(vec![link(path)]).is_err());
    }
}

#[test]
fn navigation_stays_on_the_qa_origin() {
    let allowed = |s: &str| allowed_page(&reqwest::Url::parse(s).unwrap());
    assert!(allowed(&format!("{FRONTEND}/public/render/login")));
    assert!(!allowed(&format!("{FRONTEND}.other.invalid/")));
    assert!(!allowed(&FRONTEND.replace("https:", "http:")));
    assert!(!allowed(&format!("{FRONTEND}:8080/")));
}
