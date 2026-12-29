# Aplicación de escritorio · Propuesta de integración

[Diagnóstico del servidor](backend-integration.md) · [Contratos](api-contracts.md) · [Matriz](endpoints.csv)

El escritorio parte de la plantilla React 19, TypeScript 6, Vite 8 y Tauri 2. src-tauri/src/lib.rs expone greet. No hay cliente REST empresarial ni sesión integrada. La CSP de src-tauri/tauri.conf.json está desactivada. Revisar permisos de opener y definir una política compatible con el mecanismo autorizado de Turnstile antes de distribuir.

## Flujo propuesto

React → cliente IPC tipado → comando Rust → servicio → trait de repositorio → adaptador HTTP → Express. El backend conserva las reglas de negocio y el acceso a MongoDB. Evitar comandos genéricos que acepten una URL, cabeceras o un alcance arbitrarios.

1. **Diagnóstico.** Compilación web y cargo check offline con lockfile superados. Pendientes los contratos dinámicos y pruebas en QA.
2. **Estructura.** Separar src/app, src/core, src/infrastructure y src/modules/auth. En src-tauri/src/modules/auth usar models, interfaces, repository, services y controllers. Probar servicio con repositorio simulado y errores tipados.
3. **Transporte.** En src-tauri/src/infrastructure/http configurar Reqwest por ambiente, tiempos límite, cancelación y correlación. Probar respuestas inválidas, 429 y desconexión con servidor simulado.
4. **Sesión.** Validar formularios con Zod y React Hook Form. Rust custodia credenciales de sesión y entrega a React una vista mínima. Separar caché de TanStack Query por cuenta y tenant, cancelar solicitudes y purgar al salir. Probar denegación entre tenants, expiración y cierre.
5. **Módulos.** Comenzar por una consulta autorizada del catálogo después de validar su contrato. Incorporar POS e inventario según permisos y dependencias.
6. **Persistencia.** Introducir SQLite solo para datos permitidos. Probar aislamiento y recuperación. Mantener pagos y documentos fiscales en línea hasta verificar idempotencia y confirmación.
7. **Seguridad y observabilidad.** Limitar capabilities, probar CSP, filtrar secretos y correlacionar fallos con requestId. Revisar logs y auditoría por tenant.
8. **Entrega.** Ejecutar Vitest, pruebas Rust, análisis de dependencias y secretos en CI. Generar SBOM y probar instalación EXE/MSI en Windows. Firma y publicación requieren credenciales y autorización de distribución.

## Reproducir comprobaciones desde PowerShell

~~~powershell
npm.cmd run build
$env:Path = "$HOME\.cargo\bin;$env:Path"
cargo check --offline --locked --manifest-path src-tauri/Cargo.toml
~~~

Estas comprobaciones requieren dependencias locales. No validan el instalador ni la comunicación real con el servidor.

## Fase 2 · Server Desktop

Una aplicación admite las modalidades A (CLOUD) y D (HYBRID_LAN). El comando desktop_status no acepta parámetros del cliente. DesktopService contrasta el tenant y el establecimiento activos con la asignación de gobernanza. PendingGovernance devuelve pendiente hasta disponer de una sesión y de un contrato real. Los modos comparten servicios. La dirección del catálogo público no concede permiso para operar en ningún modo.

El backend define sucursal por tenantId, codigo y version en src/models/sucursales/sucursal.js:5-13,39. Confirmar la correspondencia con establecimiento. La parametrización en src/routes/corporativo/configuracionTenantRoutes.js:329-331 requiere JWT. No se confirmó que suministre el modo de escritorio ni un destino LAN. No hay conmutación automática, replicación ni acceso directo a MongoDB.

### Ejecutar desde la raíz

~~~powershell
$env:Path = "$HOME\.cargo\bin;$env:Path"
$env:MABS_API_BASE_URL = "http://localhost:8080/api"
npm.cmd run tauri dev
~~~

En desarrollo, localhost:8080/api coincide con el proxy de mabs-frontend/vite.config.js. Para distribución configurar una base HTTPS que incluya /api. El proceso Rust lee la variable del entorno al consultar. Para compilar la versión de depuración con recursos integrados, ejecutar npm.cmd run build seguido de cargo build --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol.
