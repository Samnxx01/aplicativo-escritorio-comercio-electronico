# Integración con server-mabs · Diagnóstico inicial

Inspección estática de `C:\Users\User\Desktop\software-mabs\server-mabs`. Las referencias son relativas a ese directorio. No se arrancó el servidor, no se usaron credenciales ni se enviaron solicitudes. Un montaje en el código indica una capacidad candidata. El acceso efectivo depende del despliegue, el usuario y su alcance.

## Entrada, configuración y errores

- `package.json:58-82` declara Express ^4.21.1, express-validator ^7.0.1, jsonwebtoken ^9.0.2, Mongoose 9.13.4, New Relic ^14.3.0, Redis ^5.9.0, Socket.IO ^4.7.2 y swagger-jsdoc ^6.2.8. Son restricciones declaradas, no versiones comprobadas en producción.
- `index.js:14-27` usa PERFIL_ARRANQUE, instrumenta New Relic y delega el arranque. `src/config/env.js:4` expone SAMNX_CONFIG y la resolución del entorno. El escritorio requiere su propia URL por ambiente. No copiar la configuración privada del servidor. `src/bootstrap/startApplication.js:62-66,127-156` describe tareas periódicas y conecta sockets y MongoDB. Probar con un entorno aislado para evitar activar trabajos sobre datos reales.
- `src/app.js:60,126-146` aplica el contexto de observabilidad, sesión para /api y validación de objetos antes de las rutas. Swagger requiere autorización propia. `src/middlewares/errorRespuestaMiddleware.js:41-53` añade requestId, posiblemente nulo, al error global y trata el 404 aparte. Preservar el estado HTTP y el identificador al normalizar errores IPC. Verificar por controlador las respuestas que no pasan por este manejador.

## Catálogo y dependencias

Las referencias de la tabla parten de `src/routes/`. Los prefijos no bastan para autorizar comandos. Verificar cada operación antes de integrarla.

| Área | Evidencia | Dependencia o límite |
|---|---|---|
| Usuarios, autenticación y sesión | `registerUsuariosRoutes.js:15-21` | Sesión actual, registro, login con límites de intentos, recuperación y perfil. |
| Tenants, gobernanza, roles y permisos | `registerCatalogoRoutes.js:24-25`, `registerConfigRoutes.js:26-38` | Hay montajes paralelos en /api/config y /api/v1/config para reglas, roles, herencia y permisos corporativos. No duplicar llamadas. |
| Productos y carrito | `registerCatalogoRoutes.js:27-36,44` | Invalidación de catálogo y notificaciones de pedidos. La importación tiene tratamiento propio. |
| Inventario y bodegas | `registerCatalogoRoutes.js:36-41`, `inventario/inventarioRoutes.js:1663`, `inventory-pos/inventoryRoutes.js:42,85` | Diferenciar /api/inventario de /api/inventory para ajustes y reversión de POS. |
| Compras y proveedores | `inventario/inventarioComprasRoutes.js:39,320,575,621,636` | Proveedores, órdenes, recepciones, confirmación y kardex son operaciones separadas. |
| Devoluciones, kardex y reportes | `inventario/inventarioAjustesReportesRoutes.js:1319,1448-1512` | JWT para listar devoluciones, kardex valorizado, trazabilidad y stock. |
| Terceros y clientes | `registerCatalogoRoutes.js:45-47`, `terceros/terceroRoutes.js:97-105` | Cuenta de cliente invitado y catálogos. Pendiente delimitar las operaciones de clientes por rol. |
| POS, cajas y ventas | `pos/posRoutes.js:15-45,79-91` | Turno, productos y pagos. Se observa cierre de turno. No se confirmó un módulo independiente de arqueos. |
| Contabilidad, facturación y DIAN | `registerCatalogoRoutes.js:23,37-38`, `registerOperacionesRoutes.js:14`, `dian/dianRoutes.js:12-21` | Distinguir facturas POS, billing y trazabilidad DIAN. Una respuesta de creación no acredita aceptación fiscal. |
| Notas | `inventario/inventarioDevolucionCompraRoutes.js:320` | Nota crédito en devolución de compra. Pendiente verificar emisión fiscal de notas crédito y débito. |
| Auditoría | `carrito/carritoRoutes.js:771`, `billing/billingRoutes.js:247` | Consultas específicas de productos y reseteos con JWT. No inferir un permiso general de auditoría. |
| Pagos | `registerPagosRoutes.js:53-57` | Wompi y PayPal tienen limitadores propios. Mantener integraciones y secretos en servidor. |

## Trazabilidad de una operación

La consulta de bodegas se monta en `src/routes/registerCatalogoRoutes.js:36` y se define con JWT en `src/routes/inventario/inventarioRoutes.js:1663`. El controlador importa el servicio en `src/controllers/inventario/bodegaController.js:3`. El servicio declara dependencias de ubicación, movimientos y saldos en `src/services/inventario/bodegaService.js:5-11`. El contrato manual está en `src/interfaces/inventario/IBodegaRepository.js:1-9`. El repositorio consulta Mongoose en `src/repositories/inventario/bodegaRepository.js:1-17`. El esquema incluye ubicaciones y transformación JSON en `src/models/inventario/bodega.js:3,19,69,92-98`. Definir el DTO de escritorio a partir de la respuesta comprobada, pues las consultas lean y las transformaciones de documentos pueden diferir.

Para crear y modificar, `src/services/inventario/bodegaService.js:61,81,94,134` pasa la sesión a auditoría. `src/helpers/ejecutarEnTransaccion.js:54-93` abre sesión, inicia la transacción, confirma, aborta ante error y cierra en finally. Contempla reintentos transitorios y conexión por contexto. Esta muestra no demuestra cobertura transaccional universal ni idempotencia HTTP.

## Riesgos y pruebas de integración

1. **Sesión y tenencia.** En modo cookie comprobar doble envío CSRF mediante mabs_csrf y x-csrf-token (`src/middlewares/sesion/sesionCookie.js:7,18-19,116-119`). El alcance incluye niveles superadmin, global y corporativo (`src/middlewares/parametrizacionRealtimeMiddleware.js:40-42`). Probar cambio de cuenta, caducidad y rechazo de acceso cruzado. POS valida JWT y alcance y rechaza tenantId en el cuerpo (`src/routes/pos/posRoutes.js:15`).
2. **Duplicados.** El alta de venta exige Idempotency-Key de 8 a 128 caracteres, turno, artículos y pagos (`src/routes/pos/posRoutes.js:81-91`). Verificar en QA la respuesta ante repetición y desconexión antes de habilitar reenvíos. Mantener escrituras críticas en línea mientras falte esa garantía.
3. **Tiempo real.** `src/infrastructure/sockets/socket.js:17-42` configura /socket.io, validación de origen, adaptador distribuido, protección de IDs y canales diferenciados. `src/infrastructure/sockets/realtimeDataSocket.js:32-72` emite invalidaciones a salas públicas, autenticadas y específicas. Tratar los IDs como opacos, reconectar con la sesión vigente y volver a consultar por REST tras una invalidación autorizada.
4. **Pruebas existentes.** `tests/vigenciasTokens.test.js:1-14` utiliza node:test. `tests/comprobantesTenantScope.test.js:8,19` cubre filtrado antes de paginar y rechazo sin alcance. Se inspeccionó el código sin ejecutar esas pruebas. Añadir al cliente pruebas de contrato, errores, aislamiento de caché y pérdida de conexión con respuestas simuladas antes de validar contra QA.
