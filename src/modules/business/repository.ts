// Adaptador de React para los comandos privados. Las credenciales permanecen en Rust o en el portal.
﻿import { invoke } from "@tauri-apps/api/core";
import { validateTable, type Module, type Operation } from "./models";

/** Solicita el menú autorizado y los módulos sin lectura de vista confirmada. */
export const accessReport = () => invoke<{items:Operation[];unconfirmed:Module[]}>("business_access");
/** Devuelve solo los formularios para las pantallas que no necesitan el diagnóstico. */
export const checkAccess = async () => (await accessReport()).items;

/** Obtiene una tabla validada. La página empieza en uno y la copia local solo existe para Productos. */
export async function readModule(module: Module, offline = false, page = 1) {
  return validateTable(await invoke("business_query", { module, offline, page }));
}

/** Pide a Rust abrir la ruta en la ventana del portal tras comprobar el menú vigente. */
export const openOperation = (path: string) => invoke<void>("open_operation", { path });

/** Devuelve el foco a la ventana de inicio de sesión. */
export const focusPortal = () => invoke<void>("focus_portal");
/** Envía los campos de identificación de la venta. Rust recupera de nuevo los importes del lote. */
export const readTicket = (row:string[], page:number) =>
  invoke<import("./ticket").SaleTicket>("sale_ticket",{page,invoice:row[5],date:row[1],number:row[0]});

/** Identifica la factura por número y fecha dentro de la página consultada. */
export const previewInvoice = (row: string[], page: number) =>
  invoke<void>("invoice_preview", { page, number: row[0], date: row[1] });
