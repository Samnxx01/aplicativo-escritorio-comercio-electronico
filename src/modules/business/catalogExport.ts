// Exportación del catálogo público. Los formatos utilizan la selección de filas de la vista.
export type CatalogReport = {
  columns: string[];
  rows: string[][];
  timestamp: number;
  cached: boolean;
};

/** Describe el origen y la fecha del catálogo que se va a exportar. */
function subtitle(report: CatalogReport) {
  return (report.cached ? "Copia local" : "Catálogo CLOUD") + "  |  " +
    new Date(report.timestamp * 1000).toLocaleString("es-CO") + "  |  " + report.rows.length + " productos";
}

/** Genera el libro de cálculo en memoria. La descarga se autoriza por separado en la vista. */
export async function excel(report: CatalogReport) {
  const { default: ExcelJS } = await import("exceljs");
  const book = new ExcelJS.Workbook();
  const sheet = book.addWorksheet("Productos", {views: [{state:"frozen", ySplit:3}]});
  sheet.columns = [52,24,26,19,15].map(width => ({width}));
  sheet.addRow(["MABS   /   Productos"]);
  sheet.addRow([subtitle(report)]);
  sheet.addRow(report.columns);
  sheet.mergeCells("A1:E1");
  sheet.mergeCells("A2:E2");
  for (const i of [1,2,3]) {
    const row = sheet.getRow(i);
    row.height = i === 1 ? 30 : 22;
    row.eachCell(cell => {
      cell.fill = {type:"pattern", pattern:"solid", fgColor:{argb:i === 3 ? "FF08756D" : "FF102D40"}};
      cell.font = {bold:i !== 2, size:i === 1 ? 16 : 11, color:{argb:"FFFFFFFF"}};
    });
  }
  for (const cells of report.rows) {
    // Solo los precios son numéricos. El texto conserva ceros iniciales y evita interpretar códigos como fórmulas.
    const row = sheet.addRow(cells.map((v,i) => i === 3 && /^-?\d{1,12}(\.\d{1,2})?$/.test(v) ? Number(v) : String(v)));
    row.getCell(4).numFmt = "#,##0.00";
    row.alignment = {vertical:"middle", wrapText:true};
  }
  sheet.autoFilter = "A3:E" + (3 + report.rows.length);
  return new Uint8Array(await book.xlsx.writeBuffer());
}

/** Construye el documento paginado del catálogo y devuelve los bytes para su descarga. */
export async function pdf(report: CatalogReport) {
  const {jsPDF} = await import("jspdf");
  const doc = new jsPDF({orientation:"landscape",unit:"pt",format:"a4",compress:true});
  const widths = [306,125,140,111,88];
  const caption = subtitle(report);
  let y = 0;
  /** Repite los títulos al comenzar una página del informe. */
  function header() {
    doc.setFont("helvetica","bold").setFontSize(19).setTextColor("#102d40");
    doc.text("MABS   /   Productos",36,40);
    doc.setFont("helvetica","normal").setFontSize(10);
    doc.text(caption,36,59);
    doc.text("Página " + doc.getNumberOfPages(),805,40,{align:"right"});
    doc.setFillColor("#08756d").rect(36,73,770,23,"F");
    doc.setTextColor("#ffffff").setFont("helvetica","bold");
    let x=43;
    report.columns.forEach((label,i)=>{doc.text(label,x,88);x+=widths[i];});
    doc.setFont("helvetica","normal").setFontSize(9).setTextColor("#102d40");
    y=96;
  }
  header();
  for (const [index,row] of report.rows.entries()) {
    const lines: string[][] = row.map((value,i)=>doc.splitTextToSize(value.replace(/\s+/g," "),widths[i]-16));
    const height = Math.max(1,...lines.map(list=>list.length))*11+12;
    if (y+height>560) {doc.addPage();header();}
    if (index%2===0) doc.setFillColor("#eff6f7").rect(36,y,770,height,"F");
    let x=43;
    lines.forEach((list,i)=>{doc.text(list,x,y+14);x+=widths[i];});
    y+=height;
  }
  return new Uint8Array(doc.output("arraybuffer"));
}
