// Pruebas de consultas, documentos y aislamiento de sesión. El portal simulado evita usar credenciales reales.
﻿import test from "node:test";
import assert from "node:assert/strict";
import { search, modules, validateTable } from "../src/modules/business/models.ts";
test("14 módulos con identificadores distintos",()=>assert.equal(new Set(modules.map(m=>m[0])).size,14));
test("Buscar varios campos y ordenar sin cambiar las filas originales",()=>{
 const rows=[["Café","10"],["Café","2"],["Pan","0"]];
 assert.deepEqual(search(rows,"cafe 2",-1,false),[rows[1]]);
 assert.deepEqual(search(rows,"",1,true),[rows[0],rows[1],rows[2]]);
 assert.equal(rows[0][0],"Café");
});
test("El IPC rechaza columnas inconsistentes",()=>{
 assert.throws(()=>validateTable({columns:["SKU"],rows:[["a","b"]],cached:true,truncated:false,timestamp:1}));
});
import { difference } from "../src/modules/business/models.ts";
test("Conteos temporales respetan decimales y rechazan cifras inválidas",()=>{
 assert.equal(difference("0.3","0.2"),"0.1");
 assert.equal(difference("2","4.07"),"-2.07");
 assert.equal(difference("0","0"),"0");
 assert.equal(difference("1",""),null);
 assert.equal(difference("-1","1"),null);
});

test("Los accesos corresponden al menú recibido y se retiran al revocar", async () => {
  const {visibleModules, related} = await import("../src/modules/business/models.ts");
  const items = [{name:"Mostrador", component:"PosMostrador.tsx",path:"/admin/pos",group:"Operación"}];
  assert.deepEqual(visibleModules(items).map(m=>m[0]),["sales","pos","cash"]);
  assert.deepEqual(related("pos",items), items);
  assert.deepEqual(visibleModules([]),[]);
  assert.deepEqual(visibleModules([{...items[0], name:"Otros", component:"Otro"}]),[]);
});

test("Los 14 módulos tienen accesos vinculados a componentes de QA", async () => {
  const { modules, visibleModules, related } = await import("../src/modules/business/models.ts");
  const components = ["GestionProductos", "UsuariosTenant", "Inventario", "InventarioMovimientosPage",
    "InventarioBodegasPage", "InventarioOrdenComprasPage", "DashboardVenta", "PosMostrador",
    "ParametrizacionCajas", "TercerosCrudModalPage", "Proveedores", "ParametrizacionContable",
    "DianConsulta", "Inventario"];
  const items = components.map((component, i) => ({ component, path: "/admin/test-" + i, name: "Prueba", group: "QA" }));
  assert.deepEqual(visibleModules(items), modules);
  modules.forEach(([id], i) => {
    assert.deepEqual(related(id,[items[i]]), [items[i]]);
    assert.deepEqual(related(id,[]), []);
  });
});

test("Un nombre de menú por sí solo no habilita una consulta", async () => {
  const { visibleModules, modules } = await import("../src/modules/business/models.ts");
  assert.deepEqual(visibleModules(modules.map(([,name]) => ({name,component:"Otro"}))), []);
});

test("Escaneo por SKU y código exacto conserva ceros y detecta ambigüedad", async () => {
  const {exactProduct} = await import("../src/modules/business/models.ts");
  const rows = [["Uno","ABC","0012"],["Dos","XYZ","12"],["Otro","0012",""]];
  assert.deepEqual(exactProduct(rows,"ABC\r"), [rows[0]]);
  assert.deepEqual(exactProduct(rows,"0012"), [rows[0], rows[2]]);
  assert.deepEqual(exactProduct(rows,"12"), [rows[1]]);
  assert.deepEqual(exactProduct(rows,""), []);
  assert.deepEqual(exactProduct(rows,"AB"), []);
});

const report = {
  columns:["Producto","SKU","Código de barras","Precio","Moneda"],
  rows:[["=1+1","0008","001230","1234.50","COP"],["Café","002","003","0","COP"]],
  timestamp:1700000000, cached:true,
};
test("Excel conserva códigos y trata texto como texto, incluso si comienza con =",async()=>{
  const {excel} = await import("../src/modules/business/catalogExport.ts");
  const {default:ExcelJS} = await import("exceljs");
  const book = new ExcelJS.Workbook();
  await book.xlsx.load(await excel(report));
  const sheet = book.getWorksheet("Productos");
  assert.equal(sheet.getCell("A4").value,"=1+1");
  assert.equal(sheet.getCell("A4").formula,undefined);
  assert.equal(sheet.getCell("B4").value,"0008");
  assert.equal(sheet.getCell("C4").value,"001230");
  assert.equal(sheet.getCell("D4").value,1234.5);
  assert.equal(sheet.getCell("D5").value,0);
  assert.match(sheet.getCell("A2").value,/Copia local/);
});
test("PDF de varias páginas con filas largas",async()=>{
  const {pdf} = await import("../src/modules/business/catalogExport.ts");
  const bytes = await pdf({...report,rows:Array.from({length:80},()=>["Café ".repeat(60),"001","0002","12","COP"])});
  const body = Buffer.from(bytes).toString("latin1");
  assert.ok(body.startsWith("%PDF-"));
  assert.ok(body.match(/\/Type \/Page\b/g).length>1);
  assert.ok(body.endsWith("%%EOF"));
  const {inflateSync} = await import("node:zlib");
  const pages = [...body.matchAll(/\nstream\n([\s\S]*?)\nendstream/g)]
    .map(m=>inflateSync(Buffer.from(m[1],"latin1")).toString("latin1"));
  assert.equal(pages.length,body.match(/\/Type \/Page\b/g).length);
  for (const page of pages) assert.match(page,/MABS   \/   Productos/);
});

test("Diagnóstico descarta mensajes y datos ajenos al catálogo de códigos",async()=>{
  const {diagnosticCode} = await import("../src/modules/business/models.ts");
  assert.equal(diagnosticCode("NETWORK"),"NETWORK");
  assert.equal(diagnosticCode("SESSION: contenido privado"),"UNKNOWN");
  assert.equal(diagnosticCode(new Error("contenido privado")),"UNKNOWN");
});

test("El portal restringe la lectura al origen de QA y descarta cambios de sesión",async()=>{
  const {readFileSync}=await import("node:fs");
  const {runInNewContext}=await import("node:vm");
  const source=readFileSync(new URL("../src-tauri/src/modules/business/portal.js",import.meta.url),"utf8");
  const window={addEventListener(){}, removeEventListener(){}};
  let current="fixture", calls=0;
  const {parseEnv}=await import("node:util");
  const {FRONTEND_URL:frontend}=parseEnv(readFileSync(new URL("../.env",import.meta.url),"utf8"));
  assert.ok(frontend);
  const location={origin:frontend};
  const run=runInNewContext("("+source+")",{window,location,URL,setTimeout,clearTimeout,AbortSignal,TextDecoder,
    localStorage:{getItem:k=>k==="token"?current:null},
    fetch:async(url,options)=>{
      calls++;
      assert.equal(url.origin,location.origin);
      assert.equal(options.method,"GET");
      assert.equal(options.redirect,"error");
      return Response.json({ok:true});
    }});
  try{
    assert.equal(run("probe","/api/test","https://other.invalid"),false);
    assert.equal(window.probe,undefined);
    run("probe","https://other.invalid/api/test",frontend);
    assert.equal(window.probe.take().error,"SESSION");
    assert.equal(calls,0);
    run("probe","/api/registro/sesion/actual",frontend);
    await new Promise(resolve=>setImmediate(resolve));
    assert.equal(window.probe.take().body.ok,true);
    run("probe","/api/registro/sesion/actual",frontend);
    current="changed";
    await new Promise(resolve=>setImmediate(resolve));
    assert.equal(window.probe.take().error,"SESSION");
    assert.equal(window.probe.valid(),false);
  }finally{window.probe?.close();}
  assert.equal(window.probe,undefined);
});

test("Kardex imprime el filtro ordenado únicamente si el lote sigue vigente",async()=>{
  const {reportRows}=await import("../src/modules/business/kardex.ts");
  const data={columns:["Fecha","SKU","Bodega","Movimiento","Cantidad"],rows:[["hoy","B","Sur","Salida","5"],["hoy","A","Sur","Entrada","3"],["hoy","C","Norte","Salida","2"]],cached:false,truncated:false};
  assert.deepEqual(reportRows(data,data,"Sur",1,false),[data.rows[1],data.rows[0]]);
  for(const changed of [{rows:[]},{cached:true},{truncated:true},{columns:[]}]) {
    assert.throws(()=>reportRows(data,{...data,...changed},"",0,false),e=>e==="STALE");
  }
});

test("Alias del router QA respetan el componente exacto de cada vista", async () => {
  const {related} = await import("../src/modules/business/models.ts");
  for (const [id,component] of [["kardex","InventarioKardex.tsx"],["kardex","InventarioMovimientosTab"],
    ["users","UsuariosGobernanza"],["products","ProductosAdmin"],["clients","GestionTerceros"],
    ["warehouses","InventarioBodegasTab"],["purchases","InventarioOrdenComprasTab"]]) {
    const item={component,name:"Vista",path:"/admin/prueba",group:"QA"};
    assert.deepEqual(related(id,[item]),[item]);
    assert.deepEqual(related(id,[{...item,name:component,component:"Otro"}]),[]);
  }
});

test("Diagnóstico consulta módulos nativos salvo restricciones de la vista", async () => {
  const {planChecks}=await import("../src/modules/business/models.ts");
  const plan=planChecks([{component:"DianConsulta"}],["kardex"]);
  assert.equal(plan.length,14);
  assert.equal(plan.filter(row=>!row.skip).length,13);
  assert.match(plan.find(row=>row.id==="kardex").skip,/sin confirmar/);
  assert.equal(plan.find(row=>row.id==="products").skip,"");
});
