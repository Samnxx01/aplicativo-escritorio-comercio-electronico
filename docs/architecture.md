# Server Desktop 0.3.2 · CLOUD

[Diagnóstico del servidor](backend-integration.md) · [Contratos](api-contracts.md) · [Módulos](enterprise-modules.md)

La ventana principal carga el portal de QA. El menú nativo valida la sesión antes de abrir la ventana local de módulos. React solicita el menú a Rust mediante business_access. El comando open_operation obtiene de nuevo el menú y limita la navegación a rutas internas autorizadas en QA. El sitio remoto carece de permisos IPC.

Para las consultas, business_query recibe un identificador de módulo y paginación. El servicio revalida la sesión y el menú, comprueba la asociación en [components.json](../src/modules/business/components.json) y selecciona la ruta y las columnas. React muestra las 14 consultas después de validar la sesión y usa ese archivo para asociar los formularios web. Cuando hay una vista vinculada, Rust exige GET en mis-acciones. Sin vista, el endpoint fijo de la consulta en línea aplica sus controles de acceso. El repositorio usa HTTPS y guarda únicamente el catálogo público en SQLite. Los formularios empresariales siguen usando los servicios y permisos de MABS. No se accede directamente a MongoDB.

## Reproducir comprobaciones desde PowerShell

~~~powershell
npm.cmd run build
$env:Path = "$HOME\.cargo\bin;$env:Path"
cargo check --offline --locked --manifest-path src-tauri/Cargo.toml
~~~

Estas comprobaciones requieren dependencias locales. No validan el instalador ni la comunicación real con el servidor.
