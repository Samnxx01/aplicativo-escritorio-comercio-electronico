//! Contratos de lectura, límites de página, proyección de campos y vigencia de la sesión.
use super::{
    interfaces::Repository,
    models::{Module, Spec, Table},
};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

const SESSION: Spec = Spec {
    route: "registro/sesion/actual",
    columns: &[],
};

/// Selecciona endpoint y columnas por módulo. La interfaz nunca proporciona una URL arbitraria.
pub(super) fn spec(module: Module) -> Spec {
    use Module::*;
    let (route, columns): (&'static str, &'static [(&str, &str)]) = match module {
        Products => (
            "productos/catalogo",
            &[
                ("Producto", "nombre"),
                ("SKU", "sku"),
                ("Código de barras", "codigoBarras"),
                ("Precio", "precioFinal"),
                ("Moneda", "moneda"),
            ],
        ),
        Users => (
            "seguridad/rutas/mi-sidebar",
            &[("Acceso", "name"), ("Ruta", "path")],
        ),
        Inventory => (
            "inventario/reportes/stock-actual",
            &[
                ("SKU", "sku"),
                ("Bodega", "bodega"),
                ("Disponible", "cantidadDisponible"),
                ("Costo promedio", "costoPromedioUnitario"),
            ],
        ),
        Kardex => (
            "inventario/kardex",
            &[
                ("Fecha", "createdAt"),
                ("SKU", "sku"),
                ("Bodega", "bodega"),
                ("Movimiento", "tipoMovimiento"),
                ("Cantidad", "cantidad"),
            ],
        ),
        Warehouses => (
            "inventario/bodegas",
            &[
                ("Bodega", "nombre"),
                ("Ciudad", "ciudadNombre"),
                ("Departamento", "departamentoNombre"),
                ("Estado", "estado"),
            ],
        ),
        Purchases => (
            "inventario/compras/ordenes",
            &[
                ("Orden", "numeroOrden"),
                ("Fecha", "fechaOrden"),
                ("Proveedor", "proveedor.nombre"),
                ("Estado", "estado"),
            ],
        ),
        Sales => (
            "pos/ventas",
            &[
                ("Consecutivo", "consecutivo"),
                ("Fecha", "createdAt"),
                ("Subtotal", "subtotal"),
                ("Impuestos", "impuestos"),
                ("Total", "total"),
                ("Factura", "invoiceNumber"),
            ],
        ),
        Pos => (
            "pos/cajas",
            &[
                ("Código", "codigo"),
                ("Caja", "nombre"),
                ("Sucursal", "sucursalCodigo"),
                ("Bodega", "bodega"),
                ("Estado", "estado"),
            ],
        ),
        Cash => (
            "pos/turnos",
            &[
                ("Apertura", "apertura.fecha"),
                ("Estado", "estado"),
                ("Cierre", "cierre.fecha"),
                ("Contado", "cierre.efectivoContado"),
                ("Diferencia", "cierre.diferencia"),
            ],
        ),
        Clients => (
            "terceros/admin",
            &[
                ("Nombre", "nombreCompleto"),
                ("Razón social", "razonSocial"),
                ("Tipo", "tipoPersona"),
                ("Estado", "estado"),
            ],
        ),
        Suppliers => (
            "inventario/compras/proveedores",
            &[
                ("Proveedor", "nombre"),
                ("Tipo", "tipoProveedorNombre"),
                ("Ciudad", "ciudadNombre"),
                ("Estado", "estado"),
            ],
        ),
        Accounting => (
            "contabilidad/entidades",
            &[
                ("Entidad", "razonSocial"),
                ("País", "pais"),
                ("Activa", "activo"),
            ],
        ),
        Dian => (
            "dian/trazabilidad/facturas",
            &[
                ("Factura", "invoiceNumber"),
                ("Fecha", "issueDate"),
                ("Tipo", "type"),
                ("Envío", "transmission.status"),
                ("Total", "total"),
            ],
        ),
        Reports => (
            "inventario/reportes/alertas-stock-minimo",
            &[
                ("Producto", "nombre"),
                ("SKU", "sku"),
                ("Actual", "stockActual"),
                ("Mínimo", "stockMinimo"),
                ("Faltante", "diferencia"),
            ],
        ),
    };
    Spec { route, columns }
}

/// Recorre campos anidados separados por puntos y convierte valores escalares en texto para la tabla.
fn cell(row: &Value, path: &str) -> String {
    let value = path.split('.').fold(row, |v, key| &v[key]);
    match value {
        Value::String(s) => s.chars().take(300).collect(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "Sí" } else { "No" }.to_string(),
        _ => String::new(),
    }
}

/// Normaliza el menú, las ventas y las listas del backend. Conserva únicamente las columnas definidas en spec.
/// Marca el recorte después de 5000 filas y distingue una lista vacía de una respuesta incompatible.
fn project(module: Module, body: &Value) -> Result<Table, &'static str> {
    let spec = spec(module);
    let data = if module == Module::Users {
        if body["success"] != true {
            return Err("DENIED");
        }
        &body["menu"]
    } else {
        if body["ok"] != true {
            return Err("FORMAT");
        }
        if module == Module::Sales && body["data"]["filas"].is_array() {
            &body["data"]["filas"]
        } else {
            &body["data"]
        }
    };
    let list = data.as_array().ok_or("FORMAT")?;
    let mut rows = Vec::new();
    let mut pending: Vec<_> = list.iter().rev().collect();
    while let Some(row) = pending.pop() {
        if module == Module::Users {
            if let Some(children) = row["children"].as_array() {
                pending.extend(children.iter().rev())
            }
        }
        let cells: Vec<_> = spec.columns.iter().map(|(_, p)| cell(row, p)).collect();
        if cells.iter().any(|s| !s.is_empty()) {
            rows.push(cells)
        }
        if rows.len() > 5000 {
            break;
        }
    }
    if !list.is_empty() && rows.is_empty() {
        return Err("FORMAT");
    }
    let truncated = rows.len() > 5000;
    rows.truncate(5000);
    Ok(Table {
        columns: spec.columns.iter().map(|(s, _)| s.to_string()).collect(),
        rows,
        truncated,
        more: has_more(body),
        timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "CLOCK")?
            .as_secs(),
        cached: false,
    })
}

/// Exige identidad activa, ámbito de tenant y herencia vigente. SESSION solicita autenticación y DENIED indica falta de alcance.
pub(super) fn validate_session(body: &Value) -> Result<(), &'static str> {
    let user = &body["usuario"];
    if body["ok"] != true || user["estado"] != true || cell(user, "id").is_empty() {
        return Err("SESSION");
    }
    // El contrato de sesión distingue la colección de origen del nombre editable del rol.
    // Si el servidor devuelve ambas representaciones, deben coincidir.
    let mut confirmed = None;
    for source in [
        &user["rolInfo"]["fuente"],
        &user["auth"]["tenantScope"]["rol"]["fuente"],
    ] {
        if source.is_null() {
            continue;
        }
        let value = source.as_str().ok_or("DENIED")?.trim().to_ascii_lowercase();
        if !matches!(value.as_str(), "roles" | "rolesglobales")
            || confirmed.as_ref().is_some_and(|prev| prev != &value)
        {
            return Err("DENIED");
        }
        confirmed = Some(value);
    }
    if confirmed.is_none()
        || !user["rolCorporativoScope"].is_null()
        || !user["auth"]["rolCorporativoScope"].is_null()
    {
        return Err("DENIED");
    }
    if body["sesion"]["herenciaTenantCancelada"] == true
        || ![
            "tenantSuperAdminId",
            "tenantGlobalId",
            "tenantCorporativoId",
        ]
        .iter()
        .any(|p| !cell(user, p).is_empty())
    {
        return Err("DENIED");
    }
    Ok(())
}

/// Usa la marca explícita de continuación o calcula si quedan filas según página, límite y total.
fn has_more(body: &Value) -> bool {
    if let Some(flag) = body["hayMas"].as_bool() {
        return flag;
    }
    let p = if body["data"]["filas"].is_array() {
        &body["data"]
    } else {
        body
    };
    match (p["page"].as_u64(), p["limit"].as_u64(), p["total"].as_u64()) {
        (Some(page), Some(limit), Some(total)) => page.saturating_mul(limit) < total,
        _ => false,
    }
}
/// Consulta el estado actual del usuario. Esta operación valida la sesión sin renovar el JWT.
pub async fn authorize(repo: &impl Repository) -> Result<(), &'static str> {
    validate_session(&repo.get(&SESSION, None).await?)
}

/// Comprueba la página y revalida la sesión y el menú incluso para lecturas de SQLite.
/// Solo Productos puede guardar una copia pública completa. Usuarios reutiliza el menú de la cuenta.
pub async fn query(
    repo: &impl Repository,
    module: Module,
    offline: bool,
    page: u16,
) -> Result<Table, &'static str> {
    let paged = matches!(
        module,
        Module::Kardex | Module::Sales | Module::Purchases | Module::Clients | Module::Dian
    );
    if page == 0 || page > 9999 || (!paged && page != 1) {
        return Err("PAGE");
    }
    authorize(repo).await?;
    let sidebar = repo.get(&spec(Module::Users), None).await?;
    super::operations::check_read(repo, &sidebar, module, offline).await?;
    if offline {
        if module != Module::Products {
            return Err("DENIED");
        }
        return repo.cached();
    }

    if module == Module::Users {
        return project(module, &sidebar);
    }
    let table = project(
        module,
        &repo.get(&spec(module), paged.then_some(page)).await?,
    )?;
    if module == Module::Products {
        if table.truncated {
            return Err("LIMIT");
        }
        repo.store(&table)?;
    }
    Ok(table)
}

#[cfg(test)]
mod tests;
