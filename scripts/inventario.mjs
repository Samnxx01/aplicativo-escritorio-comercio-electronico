// Analiza estáticamente las rutas del backend de referencia y escribe docs/endpoints.csv sin ejecutar los controladores.
﻿import ts from "typescript";
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(process.argv[2], "src/routes");
const mounts = new Map(), routes = [], guards = new Map();
const compact = n => n.getText().replace(/\s+/g," ");
for (const file of [...fs.readdirSync(root,{recursive:true}).filter(f=>f.endsWith(".js")).sort(),"../app.js"]) {
  const source = ts.createSourceFile(file,fs.readFileSync(path.join(root,file),"utf8"),ts.ScriptTarget.Latest,true);
  const imports = new Map();
  for (const s of source.statements) if(ts.isImportDeclaration(s) && s.importClause?.name)
    imports.set(s.importClause?.name?.text,path.relative(root,path.resolve(root,path.dirname(file),s.moduleSpecifier.text)));
  /** Recorre el árbol de sintaxis para relacionar montajes, métodos, rutas y middleware. */
  function visit(n) {
    if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression)) {
      const owner = n.expression.expression.getText(), method = n.expression.name.text;
      let [first,...args] = n.arguments; if(method==="use" && first && imports.has(first.getText())) { args.unshift(first); first=ts.factory.createStringLiteral("/"); }
      const ref = file.replaceAll("\\","/")+":"+(source.getLineAndCharacterOfPosition(n.getStart()).line+1);
      const literal = first && ts.isStringLiteralLike(first);
      if((owner==="app" || owner==="router" && imports.has(args.at(-1)?.getText())) && method==="use" && literal) {
        const target = imports.get(args.at(-1)?.getText());
        if(target) {
          if(!mounts.has(target)) mounts.set(target,[]);
          mounts.get(target).push([first.text,ref,args.slice(0,-1).map(compact),owner==="router"?file:null]);
        }
      } else if(owner==="router" && method==="use") {
        if(!guards.has(file)) guards.set(file,[]);
        guards.get(file).push(ref+" "+n.arguments.map(compact).join(", "));
      } else if(["app","router"].includes(owner) && /^(get|put|patch|delete|post|head|options|all)$/.test(method) && first) {
        routes.push({file,ref,owner,method,url:literal?first.text:null,expr:compact(first),handler:args.pop(),args:args.map(compact),guards:[...guards.get(file)??[]]});
      }
    }
    ts.forEachChild(n,visit);
  }
  visit(source);
}
const rows=[["Método","Ruta montada","Declaración","Parámetros de ruta","Montaje","Origen","Middleware de montaje","router.use anteriores (ver alcance)","Validaciones y middleware","Controlador","Permiso efectivo","Respuesta"]];
let pending=0;
/** Reconstruye prefijos de rutas anidadas y evita volver a recorrer archivos ya visitados. */
function resolveMounts(file,seen=[]){
  if(seen.includes(file)) return [];
  return (mounts.get(file)??[]).flatMap(([base,ref,mw,parent])=>{
    if(!parent) return [[base,ref,mw]];
    return resolveMounts(parent,[...seen,file]).map(([prefix,origin,prev])=>
      [prefix+"/"+base,origin+" > "+ref,[...prev,...mw]]);
  });
}
for(const r of routes){
  const found=resolveMounts(r.file);
  for(const [base,ref,mw] of (r.owner==="app"?[["",r.ref,[]]]:found.length?found:[[null,"",[]]])){
    const url=base!==null && r.url!==null ? (base+"/"+r.url).replace(/\/+/g,"/"):"";
    if(!url) pending++;
    rows.push([r.method.toUpperCase(),url,r.expr,(url||r.expr).match(/:\w+/g)?.join(", "),ref,r.ref,mw.join(", "),r.guards.join(" | "),r.args.join(", "),r.handler?compact(r.handler).slice(0,140):"", "Por verificar",url==="/api/login/cliente"?"Ver api-contracts.md":"Pendiente"]);
  }
}
if(!rows.some(r=>r[1]==="/api/login/cliente" && r[0]==="POST")) throw Error("Revisar montaje login");
fs.writeFileSync("docs/endpoints.csv","\ufeff"+rows.map(row=>row.map(v=>'"'+String(v??"").replaceAll('"','""')+'"').join(",")).join("\n")+"\n");
console.log({total:rows.length-1,pending});



