// Hoja de cálculo temporal para revisar existencias o diferencias de caja.
﻿import { useState } from "react";
import { difference, type Module } from "./models";

/** Compara el recuento manual con la fila seleccionada. El cálculo no registra ajustes ni movimientos. */
export function CountSheet({ id, row }: { id: Module; row: string[] }) {
  const [count, setCount] = useState("");
  const inventory = id === "inventory";
  const baseline = row[inventory ? 2 : 3];
  if ((!inventory && id !== "cash") || !baseline) return null;
  const delta = difference(count.replace(",", "."), baseline);
  return <div className="worksheet">
    <label>{inventory ? "Cantidad física" : "Recuento de efectivo"}
      <input value={count} inputMode="decimal" maxLength={22} placeholder="0" onChange={e => setCount(e.target.value)} />
    </label>
    <p role="status">{!count ? "Ingresa el conteo para comparar." : delta === null ? "Revisa los valores del conteo." :
      "Diferencia frente a " + (inventory ? "disponible" : "efectivo contado") + " · " + delta}</p>
    <small>Comparación temporal. Al cerrar se descarta. No genera ajustes ni cierres.</small>
  </div>;
}
