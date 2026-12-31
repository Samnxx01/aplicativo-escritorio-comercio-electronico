//! Proyección de ventas registradas para imprimir copias de tickets POS.
use super::{interfaces::Repository, models::Module, operations, services};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Datos imprimibles de un artículo de la venta.
#[derive(Deserialize, Serialize, Debug)]
pub struct Line {
    sku: String,
    descripcion: String,
    cantidad: f64,
    #[serde(rename = "precioUnitario")]
    price: f64,
    #[serde(rename = "lineTotal")]
    total: f64,
}
/// Importes y líneas de una venta identificada sin exponer el documento completo.
#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    invoice_number: String,
    consecutivo: u64,
    created_at: String,
    items: Vec<Line>,
    subtotal: f64,
    impuestos: f64,
    total: f64,
    recibido: f64,
    cambio: f64,
}

/// Exige una única venta completada que coincida con la selección del usuario.
fn select(body: &Value, invoice: &str, date: &str, number: &str) -> Result<Ticket, &'static str> {
    if body["ok"] != true {
        return Err("FORMAT");
    }
    let data = &body["data"];
    let rows = data["filas"]
        .as_array()
        .or_else(|| data.as_array())
        .ok_or("FORMAT")?;
    let mut hits = rows.iter().filter(|r| {
        r["invoiceNumber"] == invoice
            && r["createdAt"] == date
            && r["consecutivo"]
                .as_u64()
                .is_some_and(|n| n.to_string() == number)
    });
    let sale = hits.next().ok_or("STALE")?;
    if hits.next().is_some() || sale["estado"] != "COMPLETADA" {
        return Err("STALE");
    }
    let ticket: Ticket = serde_json::from_value(sale.clone()).map_err(|_| "FORMAT")?;
    let valid = |s: &str| !s.trim().is_empty() && !s.chars().any(char::is_control);
    if !valid(invoice)
        || !valid(date)
        || ticket.items.is_empty()
        || ticket.items.iter().any(|l| {
            !valid(&l.sku)
                || !valid(&l.descripcion)
                || l.cantidad <= 0.
                || l.price < 0.
                || l.total < 0.
        })
        || [
            ticket.total,
            ticket.subtotal,
            ticket.impuestos,
            ticket.cambio,
            ticket.recibido,
        ]
        .iter()
        .any(|v| *v < 0.)
    {
        return Err("FORMAT");
    }
    Ok(ticket)
}
/// Revalida la vista de ventas y vuelve a consultar la página antes de preparar la copia.
pub async fn read(
    repo: &impl Repository,
    page: u16,
    invoice: &str,
    date: &str,
    number: &str,
) -> Result<Ticket, &'static str> {
    if !(1..=9999).contains(&page) {
        return Err("PAGE");
    }
    let menu = operations::menu(repo).await?;
    operations::require_module(&menu, Module::Sales)?;
    // El listado aplica las reglas de caja del servidor y evita aceptar identificadores arbitrarios.
    let body = repo.get(&services::spec(Module::Sales), Some(page)).await?;
    select(&body, invoice, date, number)
}

#[test]
fn only_unique_completed_sales_and_printable_fields() {
    use serde_json::json;
    let sale = json!({"estado":"COMPLETADA","invoiceNumber":"A1","consecutivo":2,"createdAt":"2026-06-01","customer":{"name":"PRIVATE"},
      "items":[{"sku":"001","descripcion":"Café","cantidad":2,"precioUnitario":4,"lineTotal":8,"productId":"PRIVATE"}],
      "subtotal":8,"impuestos":0,"total":8,"recibido":10,"cambio":2});
    let mut body = json!({"ok":true,"data":{"filas":[sale]}});
    let read = |v: &Value| select(v, "A1", "2026-06-01", "2");
    let ticket = read(&body).unwrap();
    assert_eq!(ticket.total, 8.);
    assert!(!serde_json::to_string(&ticket).unwrap().contains("PRIVATE"));
    assert!(select(&body, "A1", "2026-06-01", "3").is_err());
    body["data"]["filas"] = json!([sale, sale]);
    assert!(read(&body).is_err());
    body["data"]["filas"] = json!([sale]);
    body["data"]["filas"][0]["estado"] = json!("ANULADA");
    assert!(read(&body).is_err());
    body["data"]["filas"][0]["estado"] = json!("COMPLETADA");
    body["data"]["filas"][0]["items"] = json!([]);
    assert!(read(&body).is_err());
}
