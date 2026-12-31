// Contratos de presentación, búsqueda y diagnóstico de las consultas CLOUD.
import shortcuts from "./components.json" with { type: "json" };
﻿/** Identificador, título, descripción y grupo. El orden determina la barra lateral tras validar la sesión. */
﻿export const modules = [
  ["products", "Productos", "Catálogo público y precios publicados", "Catálogo"],
  ["users", "Usuarios y permisos", "Accesos de menú de tu sesión", "Catálogo"],
  ["inventory", "Inventario", "Stock actual por bodega", "Existencias"],
  ["kardex", "Kardex", "Movimientos de inventario recientes", "Existencias"],
  ["warehouses", "Bodegas", "Ubicaciones y estado", "Existencias"],
  ["purchases", "Compras", "Órdenes recientes y proveedores", "Operación"],
  ["sales", "Ventas", "Ventas POS y totales registrados", "Operación"],
  ["pos", "POS", "Cajas por sucursal y bodega", "Operación"],
  ["cash", "Caja y arqueos", "Turnos y diferencias reportadas al cierre", "Operación"],
  ["clients", "Clientes", "Directorio de terceros, incluidos clientes", "Directorio"],
  ["suppliers", "Proveedores", "Directorio de proveedores de compras", "Directorio"],
  ["accounting", "Contabilidad", "Entidades contables autorizadas", "Control"],
  ["dian", "Facturación DIAN", "Últimas facturas y estado del envío. Consulta informativa.", "Control"],
  ["reports", "Reportes", "Alertas de stock mínimo", "Control"],
] as const;

export type Module = (typeof modules)[number][0];
export type Table = { columns: string[]; rows: string[][]; cached: boolean; timestamp: number; truncated: boolean; more: boolean };
/** Valida la estructura recibida por IPC antes de usar índices de fila o metadatos de paginación. */
export function validateTable(value: unknown): Table {
  const table = value as Partial<Table>;
  if (!table || !Array.isArray(table.columns) || !table.columns.length ||
      !table.columns.every(x => typeof x === "string") ||
      !Array.isArray(table.rows) || table.rows.length > 5000 ||
      !table.rows.every(r => Array.isArray(r) && r.length === table.columns?.length && r.every(x => typeof x === "string")) ||
      typeof table.cached !== "boolean" || typeof table.truncated !== "boolean" || typeof table.more !== "boolean" ||
      !Number.isSafeInteger(table.timestamp)) throw "FORMAT";
  return table as Table;
}
/** Permite buscar sin distinguir mayúsculas ni tildes y conserva intactos los valores originales. */
const normalize = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
const collator = new Intl.Collator("es", { numeric: true, sensitivity: "base" });
/**
 * Filtra el lote recibido y ordena las coincidencias según la columna seleccionada.
 * @param column Índice desde cero. El valor -1 conserva el orden del lote.
 */
export function search(rows: string[][], query: string, column: number, descending: boolean) {
  const terms = normalize(query).split(/\s+/).filter(Boolean);
  const result = rows.filter(row => {
    const text = normalize(row.join(" "));
    return terms.every(term => text.includes(term));
  });
  if (column >= 0) result.sort((a, b) => {
    const x = a[column], y = b[column];
    const difference = x && y && Number.isFinite(+x) && Number.isFinite(+y)
      ? Number(x) - Number(y) : collator.compare(x, y);
    return descending ? -difference : difference;
  });
  return result;
}


/** Diferencia de conteo expresada con precisión decimal, sin redondear a moneda. */
export function difference(actual: string, recorded: string) {
  const valid = /^-?\d{1,15}(?:\.\d{1,6})?$/;
  if (!valid.test(actual) || !valid.test(recorded) || actual.startsWith("-")) return null;
  /** Utiliza enteros con seis decimales de precisión para evitar errores de coma flotante. */
  const scaled = (s: string) => {
    const [whole, fraction = ""] = s.replace("-", "").split(".");
    return BigInt(whole + fraction.padEnd(6, "0")) * (s.startsWith("-") ? -1n : 1n);
  };
  const value = scaled(actual) - scaled(recorded);
  const digits = (value < 0n ? -value : value).toString().padStart(7, "0");
  const decimal = digits.slice(-6).replace(/0+$/, "");
  return (value < 0n ? "-" : "") + digits.slice(0, -6) + (decimal ? "." + decimal : "");
}

export type Operation = { name: string; group: string; path: string; component: string };
/** Relaciona formularios por componente exacto o alias conocido, sin utilizar el nombre visible. */
export function related(id: Module, items: Operation[]) {
  return items.filter(item => shortcuts[id].includes(item.component.replace(/\.[jt]sx?$/i, "")));
}
/** Identifica los módulos asociados a formularios web. La barra de consultas nativas se habilita al validar la sesión. */
export function visibleModules(items: Operation[]) {
  return modules.filter(([id]) => related(id,items).length > 0);
}

/** Busca coincidencias completas de SKU o código de barras y conserva los posibles duplicados. */
export function exactProduct(rows: string[][], input: string) {
  const code = input.trim();
  if (!code) return [];
  return rows.filter(row => row[1]?.trim() === code || row[2]?.trim() === code);
}

const diagnosticCodes = new Set([
  "SESSION","DENIED","FORBIDDEN","ORIGIN","STORAGE","EMPTY","FORMAT","LIMIT","RATE_LIMIT",
  "NETWORK","UNAVAILABLE","OFFLINE","HTTP","CONFIG","CATALOG","EXPORT",
]);
/** Reduce los errores a una lista cerrada antes de mostrarlos en el diagnóstico. */
export function diagnosticCode(value: unknown) {
  return typeof value === "string" && diagnosticCodes.has(value) ? value : "UNKNOWN";
}

/** Indica qué lecturas debe omitir el diagnóstico. Si falta un formulario, la API evalúa la consulta nativa. */
export function planChecks(items:Operation[], unconfirmed:Module[]) {
  return modules.map(([id,name]) => ({
    id, name,
    skip: unconfirmed.includes(id) && !related(id,items).length
      ? "Lectura de la vista sin confirmar" : ""
  }));
}
