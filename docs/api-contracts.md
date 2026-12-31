# Contratos de escritorio · Fase 1

[Inventario CSV](endpoints.csv) generado desde el escritorio con Node 22 y TypeScript instalado.

~~~powershell
node scripts/inventario.mjs C:\Users\User\Desktop\software-mabs\server-mabs
~~~

El análisis sintáctico recorre src/app.js y src/routes sin ejecutar el servidor. Las referencias del CSV parten de src/routes. Cada fila representa una declaración y un montaje candidato. Puede haber alias o duplicados. El analizador sigue imports por defecto y llamadas directas de app y router. No interpreta condiciones, fábricas, rutas encadenadas ni el orden efectivo de todos los middleware. Ruta vacía indica montaje o expresión pendiente, incluyendo nómina desactivada y plantillas de billing. Las validaciones indican parte de la entrada. No equivalen al esquema completo de cuerpo, consulta y respuesta.

## POST /api/login/cliente

- En src/routes/registerUsuariosRoutes.js:18 se aplican límites de login, de fallos por IP y cuenta y de fallos por cuenta. Evitar reintentos automáticos.
- src/routes/login/InicioSesion.js:148-153 valida correo en formato email y password no vacío. src/middlewares/turnstile/validarTurnstile.js:13-16 extrae turnstileToken del cuerpo y lo verifica para la acción login. Validar en QA el flujo web autorizado desde el origen de Tauri.
- src/controllers/login/loginMabs.js:39-65 llama a PasswordLoginService.autenticar con contexto de IP y agente. HTTP 200 incluye msg, usuario y campos adicionales. Los errores previstos usan el estado del servicio y msg. También contempla 500. Los rechazos de middleware pueden tener otra forma.
- src/middlewares/sesion/sesionCookie.js:78-79,137-140 emite cookies y omite token del JSON con x-auth-mode en modo cookie. Propuesta para Rust, validar en QA el modo con token en la respuesta y mantenerlo fuera de React. No asumir renovación. Verificar cierre, expiración y revocación antes de persistir sesiones.

## Autorización

src/routes/index.js:47-80 distingue callbacks y medios públicos del flujo general. Hay transformación de identificadores, control del catálogo de endpoints, política dinámica por método y ruta, límites y bloqueos de escritura. La presencia o ausencia de validarJWT por ruta es insuficiente para deducir acceso. Verificar la política efectiva con cuentas de QA de distinto alcance. Para cada módulo confirmar entrada, respuesta, errores y aislamiento antes de habilitar sus comandos.

## Catálogo de navegación

GET /api/seguridad/rutas/listarRutas/public está montado en registerSeguridadRoutes.js y declarado en src/routes/seguridad/rutas.read.js:44. El controlador src/controllers/rutas/rutasConsultaController.js:20-28 devuelve success, message, total y data. El servicio src/services/rutas/rutasListadoService.js:544-580 filtra el catálogo público. El comando public_routes solo entrega nombres y rutas del menú público según los indicadores de visibilidad. Las rutas públicas /public/render/ con un slug se abren en la ventana principal de https://qa-azure.mabsbygabs.com. Requieren conexión y usan el frontend web publicado. El sitio remoto no recibe permisos IPC. Ver [consultas locales](enterprise-modules.md).

GET /api/seguridad/rutas/mi-sidebar requiere validarJWT en src/routes/seguridad/rutas.read.js:113. Alimenta Operaciones y la consulta de Usuarios y permisos. No sustituir el menú personal con el listado administrativo.

GET /api/seguridad/rutas/mis-acciones?paths=<ruta> evalúa la sesión para una sola vista por solicitud. Para las consultas empresariales se exige success=true, data.paths con una única ruta idéntica, data.sinVistaRegistrada=false y GET en data.metodos. La autorización del recurso sigue a cargo de la API.

## Inicio y acceso en QA

El comando open_home solo acepta la ventana principal local y resuelve la página de inicio a partir del catálogo. La navegación web se limita al origen QA y al origen local de arranque. La interfaz publicada gestiona Ingresar, la sesión y el menú privado en esa misma ventana. Rust lee la cookie segura HttpOnly mabs_sess y sus fragmentos para consultar la sesión y los módulos en los orígenes autorizados. React no recibe el JWT. Validar en QA el acceso por rol, expiración, revocación y cierre de sesión antes de habilitar operaciones empresariales.
\n## Documentos y sesión del portal\n\nGET /api/invoices/{id}/representacion-grafica devuelve la representación de una factura aceptada. El identificador proviene del listado autorizado. Las consultas del portal se ejecutan sobre el proxy de QA con su sesión existente. GET /api/registro/sesion/actual valida el contexto y no renueva el JWT.\n