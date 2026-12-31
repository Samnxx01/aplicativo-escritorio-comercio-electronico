import { invoke } from "@tauri-apps/api/core";
import { validateTable, type Module, type Operation } from "./models";

export const accessReport = () => invoke<{items:Operation[];unconfirmed:Module[]}>("business_access");
export const checkAccess = async () => (await accessReport()).items;

export async function readModule(module: Module, offline = false, page = 1) {
  return validateTable(await invoke("business_query", { module, offline, page }));
}

export const openOperation = (path: string) => invoke<void>("open_operation", { path });

export const focusPortal = () => invoke<void>("focus_portal");
export const readTicket = (row:string[], page:number) =>
  invoke<import("./ticket").SaleTicket>("sale_ticket",{page,invoice:row[5],date:row[1],number:row[0]});

export const previewInvoice = (row: string[], page: number) =>
  invoke<void>("invoice_preview", { page, number: row[0], date: row[1] });
