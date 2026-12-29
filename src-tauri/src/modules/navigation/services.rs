use super::{
    interfaces::RouteRepository,
    models::{Catalog, Link, Row},
};
use std::collections::HashSet;

pub async fn load(repo: impl RouteRepository) -> Result<Vec<Link>, &'static str> {
    visible(repo.public_catalog().await?)
}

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
