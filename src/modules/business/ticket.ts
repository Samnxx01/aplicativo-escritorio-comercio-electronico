// Impresión de copias de ventas y soporte de documentos temporales.
export type SaleTicket = {
  invoiceNumber: string; consecutivo: number; createdAt: string;
  items: { sku:string; descripcion:string; cantidad:number; precioUnitario:number; lineTotal:number }[];
  subtotal:number; impuestos:number; total:number; recibido:number; cambio:number;
};
const amount = new Intl.NumberFormat("es-CO",{maximumFractionDigits: 6});
/** Formatea las líneas e importes de la venta recibida sin recalcular los totales del backend. */
export function receiptLines(sale: SaleTicket) {
  const date = new Date(sale.createdAt);
  if (!Number.isFinite(date.valueOf()) || !sale.items.length) throw "FORMAT";
  return [
    "MABS · COPIA POS", "Consulta de venta", "No sustituye la factura",
    "Factura " + sale.invoiceNumber, "Consecutivo " + sale.consecutivo,
    date.toLocaleString("es-CO",{timeZone:"America/Bogota"}) + " COT",
    ...sale.items.map(i=>[i.sku+" · "+i.descripcion,
      amount.format(i.cantidad)+" × "+amount.format(i.precioUnitario),
      "Importe "+amount.format(i.lineTotal)].join("\n")),
    "Subtotal "+amount.format(sale.subtotal), "Impuestos "+amount.format(sale.impuestos),
    "TOTAL "+amount.format(sale.total), "Recibido "+amount.format(sale.recibido),
    "Cambio "+amount.format(sale.cambio)
  ];
}

/** Prepara una copia con el ancho imprimible del rollo elegido y contenido de texto plano. */
export function printReceipt(sale: SaleTicket, roll: 58|80) {
  const paper=document.createElement("article");
  paper.className="sale-print";
  paper.style.width=roll===58?"48mm":"72mm";
  for(const line of receiptLines(sale)){
    const block=document.createElement("div");
    block.textContent=line;
    paper.appendChild(block);
  }
  printPaper(paper);
}

/** Monta el documento durante el diálogo de impresión y lo retira al finalizar o cancelar. */
export function printPaper(paper: HTMLElement) {
  document.body.appendChild(paper);
  // Al abrir el diálogo se pierde el foco y se limpia la vista de React. El documento debe sobrevivir hasta terminar.
  const remove=()=>paper.remove();
  window.addEventListener("afterprint",remove,{once:true});
  try {window.print();}
  finally {window.removeEventListener("afterprint",remove); remove();}
}
