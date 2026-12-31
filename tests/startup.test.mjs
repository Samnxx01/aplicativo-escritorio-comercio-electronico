// Pruebas de errores públicos, cancelación y límites de reintento sin esperar a la red.
﻿import test from "node:test";
import assert from "node:assert/strict";
import { explain, retryDelay, recoverRead } from "../src/routes/startup.ts";

test("Solo hay dos reintentos para fallos temporales", () => {
  for (const error of ["NETWORK", "PORTAL_NETWORK", "UNAVAILABLE", "PORTAL_UNAVAILABLE"]) {
    assert.deepEqual([0, 1, 2, 3].map(n => retryDelay(error, n)), [2000, 5000, null, null]);
  }
});
test("Nunca se reintentan automáticamente rechazos ni límites", () => {
  for (const error of ["RATE_LIMIT", "HTTP", "CONFIG", "CATALOG", "NO_HOME", "PORTAL_HTTP", "PORTAL_FORMAT", "UNKNOWN"]) {
    assert.equal(retryDelay(error, 0), null);
  }
});
test("Los mensajes distinguen el portal de la API y ocultan detalles internos", () => {
  assert.notEqual(explain("NETWORK"), explain("PORTAL_NETWORK"));
  assert.equal(explain("secret"), explain("__proto__"));
  assert.ok(!explain("secret").includes("secret"));
});

test("Las lecturas se recuperan tras dos fallos temporales", async () => {
  const waits = [];
  let calls = 0;
  const result = await recoverRead(async () => {
    if (++calls === 1) throw "NETWORK";
    if (calls === 2) throw "UNAVAILABLE";
    return "ok";
  }, () => true, async delay => waits.push(delay));
  assert.equal(result, "ok");
  assert.deepEqual(waits,[2000,5000]);
});
test("Cancelar una vista durante la espera impide nuevas lecturas", async () => {
  let active = true, calls = 0;
  await assert.rejects(recoverRead(async () => { calls++; throw "NETWORK"; },
    () => active, async () => {active=false;}), reason => reason === "CANCELLED");
  assert.equal(calls,1);
});
test("Sin reintentos de autorización ni de límites y máximo tres intentos de red", async () => {
  for (const code of ["SESSION","DENIED","RATE_LIMIT","HTTP","NETWORK"]) {
    let calls = 0;
    await assert.rejects(recoverRead(async () => {calls++; throw code;}, () => true, async () => {}), reason => reason === code);
    assert.equal(calls,code==="NETWORK"?3:1);
  }
});
