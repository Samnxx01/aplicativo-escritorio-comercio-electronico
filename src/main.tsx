// Cada ventana local monta su propia raíz de React. App decide qué vista corresponde a la etiqueta de Tauri.
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
