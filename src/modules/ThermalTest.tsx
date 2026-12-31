// Muestra de impresión local independiente de las ventas.
import { useState } from "react";
import "./thermal.css";

/** Adapta la regla al rollo de 58 u 80 mm. El controlador de Windows decide el corte del papel. */
export function ThermalTest() {
  const [wide, setWide] = useState(false);
  const roll = wide ? 80 : 58;
  const area = wide ? 72 : 48;
  return <main className="printer">
    <header>
      <small>MABS · Diagnóstico</small>
      <h1>Prueba de impresora térmica</h1>
      <p>Elige el ancho del rollo. En Windows selecciona la impresora y el mismo tamaño de papel, escala del 100 % y márgenes mínimos. Desactiva encabezados y pies de página.</p>
      <p>Si la térmica tiene cortador, activa el corte al final del trabajo en las preferencias del controlador de Windows y comprueba que el papel se separe al terminar.</p>
      <fieldset><legend>Ancho del rollo</legend>
        {[58,80].map(n => <label key={n}>
          <input type="radio" name="roll" checked={roll===n} onChange={()=>setWide(n===80)} /> {n} mm
        </label>)}
      </fieldset>
    </header>
    <article style={{width:area+"mm"}} aria-label="Muestra de impresión">
      <strong>MABS</strong>
      <b>PRUEBA DE IMPRESIÓN</b>
      <div>Rollo de {roll} mm</div>
      <div>Área de {area} mm</div>
      <div className="ruler"><span>0</span><span>{area} mm</span></div>
      <div>ÁÉÍÓÚ áéíóú Ññ</div>
      <div>0123456789 $ % +</div>
      <div>FIN DE PRUEBA</div>
      <b>SIN VALOR COMERCIAL</b>
    </article>
    <footer>
      <button onClick={()=>window.print()}>Abrir diálogo de impresión</button>
      <small>Comprueba que ambos extremos de la regla se ven y que su longitud impresa coincide con la indicada.</small>
    </footer>
  </main>;
}
