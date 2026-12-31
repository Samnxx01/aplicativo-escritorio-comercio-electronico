// Preparación del lote de movimientos de inventario para imprimir.
import { search, type Table } from "./models.ts";
import { printPaper } from "./ticket.ts";

/**
 * Compara la tabla visible con la lectura reciente antes de reproducir filtros y orden.
 * @throws STALE si cambia la tabla o la respuesta es incompleta. EMPTY si el filtro elimina todas las filas.
 */
export function reportRows(previous:Table, fresh:Table, query:string, column:number, desc:boolean) {
  if (fresh.cached || fresh.truncated || fresh.columns.length!==5 ||
      JSON.stringify([previous.columns, previous.rows])!==JSON.stringify([fresh.columns,fresh.rows])) throw "STALE";
  const rows=search(fresh.rows,query,column,desc);
  if(!rows.length) throw "EMPTY";
  return rows;
}

/** Construye el documento con texto plano y la hora de Colombia. La impresión cubre únicamente el lote indicado. */
export function printKardex(previous:Table, fresh:Table, batch:number, query:string, sort:{column:number;desc:boolean}) {
  const rows=reportRows(previous,fresh,query,sort.column,sort.desc);
  const paper=document.createElement("article");
  paper.className="kardex-print";
  const title=document.createElement("h1");
  title.textContent="MABS · Movimientos de Kardex";
  const info=document.createElement("p");
  info.textContent=["Lote "+batch, rows.length+" de "+fresh.rows.length+" movimientos del lote",
    query.trim()?"Con filtro":"Sin filtro", new Date(fresh.timestamp*1000).toLocaleString("es-CO",{timeZone:"America/Bogota"})+" COT"].join(" · ");
  const table=document.createElement("table");
  const head=table.createTHead().insertRow();
  for(const label of fresh.columns) {
    const cell=document.createElement("th");
    cell.textContent=label; head.append(cell);
  }
  const body=table.createTBody();
  for(const values of rows) {
    const row=body.insertRow();
    for(const value of values) row.insertCell().textContent=value;
  }
  paper.append(title,info,table);
  printPaper(paper);
}
