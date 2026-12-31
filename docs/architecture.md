# Server Desktop 0.3.5 · CLOUD

[Diagnóstico del servidor](backend-integration.md) · [Contratos](api-contracts.md) · [Módulos](enterprise-modules.md)

La ventana principal carga el portal de QA. La ventana se crea sin menú. El observador de rutas detecta cambios del portal cada 250 ms, incluso al navegar sin recargar la página. Solo en /admin y sus descendientes verifica la sesión al cambiar de ruta y cada 30 segundos. Se oculta el menú al salir de esa zona o al fallar la autorización. Cada acción vuelve a verificar el acceso. React solicita el menú a Rust mediante business_access. El comando open_operation obtiene de nuevo el menú y limita la navegación a rutas internas autorizadas en QA. El sitio remoto carece de permisos IPC.

La fuente administrativa se obtiene de usuario.rolInfo.fuente o usuario.auth.tenantScope.rol.fuente en la sesión actual. Se aceptan roles y rolesGlobales. Si ambas fuentes están presentes deben coincidir. Una fuente ausente, desconocida, corporativa o un rolCorporativoScope activo bloquea el acceso. El nombre visible del rol y el identificador de tenant por sí solos no otorgan permisos.

Para las consultas, business_query recibe un identificador de módulo y paginación. El servicio revalida la sesión y el menú, comprueba la asociación en [components.json](../src/modules/business/components.json) y selecciona la ruta y las columnas. React muestra las 14 consultas después de validar la sesión y usa ese archivo para asociar los formularios web. Cuando hay una vista vinculada, Rust exige GET en mis-acciones. Sin vista, el endpoint fijo de la consulta en línea aplica sus controles de acceso. El repositorio usa HTTPS y guarda únicamente el catálogo público en SQLite. Los formularios empresariales siguen usando los servicios y permisos de MABS. No se accede directamente a MongoDB.

## Reproducir comprobaciones desde PowerShell

~~~powershell
npm.cmd run build
$env:Path = "$HOME\.cargo\bin;$env:Path"
cargo check --offline --locked --manifest-path src-tauri/Cargo.toml
~~~

Estas comprobaciones requieren dependencias locales. No validan el instalador ni la comunicación real con el servidor.
